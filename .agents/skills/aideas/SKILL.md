---
name: aideas
description: Works on the Aideas plugin for Rustbbo (an AI room designer chat with blueprint preview, G-Presets export and marketplace questions). Use when changing its UI, bot animations, shapes/colours, chat flow, snapshot, preset JSON, translations, tests, packaging or publication.
---

# Aideas

Aideas is the Rustbbo plugin at `plugins/aideas/`. It is written in Rust (WASM) with the Rustbbo plugins API. It has no external image assets for the bot: the character is drawn in code with the Sketch canvas API.

## Layout

- `Cargo.toml` — metadata, permissions, 9-language texts, news.
- `src/lib.rs` — plugin struct, events, commands (`:aideas`, `:aideas-ask <words>`, toolbar icon), window, API calls to OpenCode, marketplace lookup, animations.
- `src/room.rs` — snapshot: room pieces, inventory, Builders Club lent furniture, allowed counts.
- `src/prompt.rs` — OpenCode request/response/error types and user message.
- `src/guide.md` — the system prompt sent to the model (the real skill of the AI).
- `src/plan.rs` — parser and validator of the model JSON, G-Presets output.
- `src/tests.rs` — tests with `plugins::testing::Client`.
- `texts/*.json` — es, pt, de, fr, it, nl, fi, tr (English is the source text in code).
- `images/icon.png` — 40x40 logo (Mint Circle botijo default).
- `pictures/` — real demo screenshots used by the shop page.
- `README.md` — documentation and sources.

## Rules of this plugin

- Never invent behaviour or data. Wired configuration strings/pricing come from the hotel or real templates, never from guesses.
- The user-facing term for the preview is **blueprints**, never "ghosts".
- Default bot: Circle, Mint. Shapes: Circle, Squircle, Pebble, Hexagon. Colours: Mint, Sky, Cobalt, Lilac, Bubblegum, Cherry, Honey, Lime (botijo palette with gradients).
- Permissions stay minimal: `web` (host opencode.ai, GET+POST, Authorization + x-opencode-session), `inventory`, `clipboard`, `shop`. Never speak/walk/furni/automation.
- All user-visible strings must exist in the 8 `texts/*.json` files. Run `cargo plugin check` to confirm no missing or unused keys.
- No comments in code; small focused modules; strong types.

## Commands

```
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
cargo plugin check     # clippy + tests + metadata + pictures
cargo plugin pack      # creates dist/aideas.plugin
```

Install locally for testing:

```
Copy-Item dist\aideas.plugin C:\Projects\Rustbbo\plugins\aideas.plugin -Force
```

The plugin stores the key at `C:\Projects\Rustbbo\plugins\aideas.data\key.json` and settings at `aideas.settings.json` (fields: billing, model, prompt, send_inventory, show_ghosts, hide_room, use_club, shape, color).

## Testing in demo (headless)

Rustbbo demo with all installed plugins (Presets, Ezbuilder, Robosort, BuildKit, Trade calculator, Aideas):

```
$args = '--demo --plugins "C:\Projects\Rustbbo\plugins" --snapshot "<png>" --seconds 60 --size 1100,720 --move 20,20 --click 785,609 --type ":aideas-ask A prompt" --key enter ... --move 20,20 --click 721,74'
```

Important detail of `--snapshot`: camera/click steps start after `seconds / 3` and run one every 0.6 s, so the number of steps must fit before `seconds`. The "Furni give light now" tutorial opens in demo: close it first with a click at `(785, 609)` (Done). The Aideas window close X is at `(721, 74)` once it is on top. With the room visible after closing the window, the blueprints are visible in the room.

Use `:aideas-ask <words>` to ask from chat without clicking UI controls. Multiple turns can be simulated with clicks on the prompt field / Send, but focus moves to the plugin window after the first command: type the second prompt in the prompt field.

## Testing live

Only with the user's explicit permission: use their browser session to get a fresh ticket (`POST /api/client/clientv2url` with `x-habbo-fingerprint`), then run `rustbbo.exe --ticket ... --fingerprint ... --hotel com.br --plugins ...`. Never commit real user data, room names or tickets.

## Sources (also shown in Settings → Sources)

Furniture and wired knowledge draws on:
- https://wiredsnippets.com/ (wired guides, overviews, courses)
- https://habboxwiki.com/ (furni and wired wiki)
- https://www.habbone.fr/furnidex (every furni across hotels)
- https://www.habbone.fr/wiki/wired (wired boxes, measured settings)
- https://www.habbobites.com/articles/wired-guides
- https://www.easywired.de/
- https://habborator.org/furniture/

When new knowledge from a website is added to `src/guide.md` or another guide, update this list, the README and the Settings `Sources` fold.
