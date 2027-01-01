# Proposal: Plugins interop and discovery API (Rustbbo)

Status: implemented in Rustbbo in [PR #59](https://github.com/michyaraque/rustbbo/pull/59), pending review. Needed for Agent to discover and drive other plugins without sending chat.

## Problem

Plugins are isolated WebAssembly programs. Today a plugin can only expose `:commands`, keys, windows and panels to the player; there is no call to list installed plugins, discover what they do, run another plugin's command, open its window or exchange events. The only way to use another plugin is the player typing its command, and an assistant has to hardcode a catalogue that falls behind whenever a new plugin is installed.

## Goals

- Let a plugin (with the `plugins` permission) discover the running plugins and what each exposes: description, category, commands with help and usage, and window titles.
- Let it invoke another plugin's command action as if the player had typed it (never through the hotel chat, so nothing is sent to the server or seen by others).
- Let it open a window of another plugin.
- Let plugins exchange small typed messages (topic + payload) without polling the filesystem.
- Respect permissions, avoid loops and keep built plugins working (additive API change).

## API (new area `Plugins`, added last in `areas!`)

```rust
pub struct PluginCommand {
    pub name: String,  // without ':', e.g. "sort"
    pub help: String,  // what it does, in the language of the player
    pub usage: String, // how it is written with arguments, e.g. ":sort <words>"
}

pub struct PluginInfo {
    pub id: String,          // package id, e.g. "robosort"
    pub name: String,        // display name in the player's language
    pub version: String,
    pub author: String,
    pub description: String, // short description of the package in the player's language
    pub category: String,    // package category, such as "building", or empty
    pub commands: Vec<PluginCommand>, // commands it listens to
    pub windows: Vec<String>, // titles of the windows it opens
}

#[plugin_macros::calls(Plugins)]
pub trait PluginsHost {
    /// The plugins that are running, with what they do: their description, commands, usage and windows.
    fn installed(&mut self) -> Vec<PluginInfo>;

    /// Runs an action of another plugin that listens to the command `:command words`.
    /// Returns true when the target exists and has that command.
    #[needs(Plugins)]
    fn invoke(&mut self, plugin: &str, command: &str, words: &str) -> bool;

    /// Opens a window of another plugin by its title.
    #[needs(Plugins)]
    fn open(&mut self, plugin: &str, window: &str) -> bool;

    /// Sends a message to every running plugin that has the `plugins` permission.
    #[needs(Plugins)]
    fn post(&mut self, topic: &str, payload: &str);
}
```

New event delivered to `Events::plugin_message(&mut self, message: &PluginMessage)`:

```rust
pub struct PluginMessage {
    pub from: String,    // plugin id of the sender
    pub topic: String,   // 1..=64 chars, [a-z0-9_.-]
    pub payload: String, // up to 4096 bytes of UTF-8, author-defined (JSON recommended)
}
```

## Permission

`plugins = "plugins"` — "See, run the commands of and open the windows of other plugins, and exchange messages with them." It is listed in the red warning before install like the others and declared in `Cargo.toml`. Calling `invoke` also requires `automation` when it is done by a timer or another automatic trigger, consistent with existing rule 24. The target plugin's own permissions are still enforced by the client for every call the target makes: invoking never borrows the caller's permissions nor bypasses the target's checks.

## Client implementation notes

- `crates/plugins/src/api/plugins.rs`: trait and structs above, added to `crates/plugins/src/api/mod.rs` and the `areas!` list at the end (keeps serialized `Call` variant order; bump `ADDITIONS` 13 -> 14).
- `crates/plugins/src/permission.rs`: add `Plugins = "plugins"`; regenerate `needs.rs`, docs and catalogue tests (`cargo test -p plugins`).
- `crates/client/src/modules/client_plugins/desk/peers.rs` (named `peers` so it does not shadow the `plugins` crate): implement `PluginsHost`.
  - Keep a read-only snapshot of the running plugins (id, name, version, author, description, category, commands with help/usage, windows) in host state updated by `Plugins::listen` / roster changes, so `installed()` answers with everything a plugin needs to discover what is installed in the same frame.
  - `invoke`: validate `plugin` and `command` (lowercase ASCII, no spaces/colons), then emit a host event `Event::PluginInvoke { plugin, command, words }`. `Plugins::event` resolves it against `self.running`, calls the same path as `trigger(Command(name), Argument::Words(words))`, and ignores keys/menus.
  - `open`: emit `Event::PluginOpen { plugin, window }`; `Plugins::event` finds the action with a `Place::Window` whose title matches `window` and calls `self.open(ctx, index, action, Argument::Nothing)`.
  - `post`: emit `Event::PluginPost { from, topic, payload }`; in `Plugins::event`, enqueue a `Heard` event only for listening plugins with the `plugins` permission; `tell` delivers `plugin_message`.
- Add `Event::PluginInvoke`, `Event::PluginOpen`, `Event::PluginPost` to `crates/client/src/host/event.rs`; add `EventKind::PluginMessage` and `PluginMessage` event to `crates/plugins/src/events`.
- Loop protection: a call stack depth limit of 4 and a budget of 20 invocations per plugin per frame; exceeding it is refused and logged. Sending a `post` from inside `plugin_message` is allowed but counted in the same budget per frame.
- Plugins without the `plugins` permission still receive nothing and their calls fail at the gate; an unknown plugin or command returns `false` without side effects.
- Testing: `plugins::testing::Client` gets `has_plugin(PluginInfo)` to list another plugin, `plugin_call(plugin, command, words)` to answer one exact `Plugins.invoke`, and `plugin_messages()` for what `Plugins.post` sent; `did(|| Plugins.invoke(...))` and `did(|| Plugins.open(...))` record calls.
- Docs: regenerate `docs/plugins/reference.md`, `calls.md`, `events.md`, `things.md` and `permissions.md` with the existing generator tools.

## Agent usage once shipped

- Agent no longer hardcodes the plugin catalogue: it calls `Plugins.installed()` and turns the discovered plugins, their descriptions, commands (name, help, usage) and windows into its prompt. A new plugin is picked up as soon as it is installed and running.
- Instead of only offering Copy command, Agent can call `Plugins.invoke(id, command, words)` after the player clicks a confirmation button in the chat.
- Examples: `:sort all` -> `Plugins.invoke("robosort", "sort", "all")`, opening Presets -> `Plugins.open("presets", "Presets")`, proposing a marketplace alert -> `Plugins.invoke("market-watch", "market-alert", "")`.

## Out of scope

- Reading another plugin's settings or memory.
- Sending room chat on behalf of a plugin (still needs `speak`; Agent never requests it).
