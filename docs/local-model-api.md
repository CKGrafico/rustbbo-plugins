# Proposal: local model endpoints and command-line models (Rustbbo)

Status: proposed, pull request in rustbbo#58 (https://github.com/michyaraque/rustbbo/pull/58), not merged yet. Needed for Agent to talk to a model running on the player's computer (Ollama, LM Studio, llama.cpp...) or to an installed command-line model such as `claude -p`.

## Problem

Today the `web` permission of a plugin is `https` only, to hosts named in `Cargo.toml`, and it explicitly refuses loopback and private addresses (`localhost`, `127.0.0.1`, `192.168.x.x`): see `docs/plugins/web.md`, "What is allowed". Plugins also have no way to run a local program. So Agent can only talk to OpenCode's hosted endpoint, and a player who runs a model at home cannot use it.

## Goals

- Let a plugin opt in to loopback endpoints, declared in its `Cargo.toml` and shown to the player before installing, like any other host.
- Keep the promise that a plugin never reaches the player's computer or their network unless the player approved exactly that.
- Give a safe path for `claude -p` and similar CLI models without opening arbitrary process execution.
- Additive: existing plugins keep working unchanged.

## Part 1 — loopback origins in `web` (recommended)

Add an optional `local` list of origins beside `hosts` in the `web` permission:

```toml
[package.metadata.plugin.permissions.web]
hosts = ["opencode.ai"]
local = ["http://localhost:11434", "http://127.0.0.1:3456"]
methods = ["GET", "POST"]
headers = ["Authorization", "x-opencode-session"]
en = "To ask an AI model for room designs"
does = { en = "Sends your messages to the model you choose, OpenCode or one running on this computer" }
```

Rules:

- Only `http` or `https`, only an explicit loopback host: `localhost`, `127.0.0.1` or `[::1]`, and an explicit port (`http://localhost:11434`). No other host names, no LAN addresses, no DNS resolution, no wildcard ports.
- `local` and `hosts` are checked the same way: the address a request asks for has to start with a declared origin. An `https` origin is never downgraded to `http`, and redirects to an origin not declared are refused.
- `cargo plugin check` treats a loopback literal like any other address: missing origin says the exact `local = [...]` entry to add, and an unused origin is reported.
- The page of the plugin shows a separate block before install, with its own words: **Connect to a program on this computer: localhost:11434**, followed by the author's `en` reason and `does` text. Adding or changing a `local` origin re-asks the player, the same as adding a host.
- A local origin does not weaken `hosts`: a plugin that only asks a local model does not need any public host.
- Same limits as any request (four at once, 2 MB answer, 256 KB sent, same timeout). In the Chrome version the local server has to allow CORS, as with any page.

Why a separate list and not just `hosts = ["localhost"]`: a host alone cannot express the port, and writing `localhost` next to public sites would hide the fact that the plugin is reaching into the player's computer. A block of its own is readable and auditable.

## Part 2 — command-line models (`claude -p`)

A plugin cannot run programs, and it should not get general process execution. Two routes:

### A. A local bridge the player runs (no new permission, recommended)

The player runs a small bridge program from the repository, `tools/local_bridge.mjs`, which listens on loopback (default `http://127.0.0.1:3456`) and answers the same OpenAI-compatible routes Agent already uses:

- `POST /v1/chat/completions` → runs `claude -p --no-session-persistence --output-format json` with the system prompt and the messages on stdin, and answers `{"choices":[{"message":{"content": "<result>"}}]}`.
- `GET /v1/models` → lists a single `claude-code` model (or the `--model` the bridge was started with).

Agent only needs **Part 1** to reach it. Ollama, LM Studio and llama.cpp already speak that API themselves and need no bridge at all. Command:

```sh
node tools/local_bridge.mjs --port 3456
```

It uses `claude` from the PATH; `--claude <path>` selects another install, `--model` changes the id it lists, and `--timeout` caps each run (seconds, default 300).

### B. Optional `program` permission (later, if needed)

If a future player should not have to start a bridge, a new permission could let a plugin run one declared executable with fixed arguments:

```toml
[package.metadata.plugin.permissions.program]
programs = ["claude"]
```

It needs its own design (stdin/stdout only, no shell, no inherited environment, timeout, cancel, one run at a time, the player approves the exact program and sees it in red before installing). It is **not** required for this feature: route A covers `claude -p` with no new client permission beyond Part 1. Recommend Part 1 now and leave B as a separate decision.

## Providers Agent will offer in its settings

A **Source** setting with one place for the model, the endpoint and the key:

- **OpenCode Go** and **OpenCode Pay as you go** — the current source, with an API key (`opencode.ai`).
- **Anthropic (Claude)** — API key and model (`api.anthropic.com`).
- **OpenAI** — API key and model (`api.openai.com`).
- **OpenRouter**, **Groq**, **Mistral**, **DeepSeek**, **Google Gemini** — API key and model, each on its declared host.
- **Local endpoint** — loopback origin, such as Ollama (`http://localhost:11434`), LM Studio (`http://localhost:1234`), llama.cpp (`http://localhost:8080`) or the Claude Code bridge (`http://127.0.0.1:3456`); optional key, model listed from `/models` or typed.
- **Claude Code via `claude -p`** — through `tools/local_bridge.mjs` on loopback: the player starts the bridge, chooses Local and picks the `claude-code` model.

Every remote host goes in `hosts` of the `web` permission of Agent's `Cargo.toml`, so the player reads the exact list before installing; every local origin goes in `local`, also before installing. A player who only uses OpenCode still sees the declared list of all providers, which is the price of the plugin format: a plugin can only reach what it declared. If a provider must not be in the list of a player, it can be left out of Agent's next version.

## What Agent changes when Part 1 lands

- New setting **Source**: OpenCode Go / OpenCode Pay as you go / Local endpoint.
- **Local endpoint** field (for example `http://localhost:11434/v1` or `http://127.0.0.1:3456/v1`) and an optional key, only sent if filled. Models read from `<endpoint>/models` when the server lists them, or typed by hand (`claude-code` for the bridge).
- No OpenCode API key needed for a local source; onboarding shows the source choice first.
- `Cargo.toml` declares `local = ["http://localhost:11434", "http://127.0.0.1:3456"]` (and `http://127.0.0.1:11434` if needed) and the `does` text names both OpenCode and the local program.
- Everything sent is the same as today: prompt, room size, furniture codes, tiles, rotations, pointed furni, floor grid, optionally inventory and market prices. Nothing about the player.
- Tests: `client.page_replies("http://localhost:11434/v1/chat/completions", ...)` answers a local request the same as any page.

## Testing the proposal

Once Part 1 is in `plugins` and the client:

1. `cargo plugin check` on Agent: a missing `local` origin is reported with the exact entry; an unused origin is reported.
2. A client test proves `Web.request` to `http://localhost:<port>` succeeds when declared and is refused with the current wording when not; `https://example.com` still works only when listed in `hosts`.
3. `tools/local_bridge.mjs` answers `/v1/models` and `/v1/chat/completions` with a canned reply in its own test, and with `claude -p` when the CLI is installed.
