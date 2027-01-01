---
name: plugin-macros
description: Macros and clicks plugin for Rustbbo — Records your clicks, plays them with a key and changes what each click does. Use when Agent is asked to drive, mention or explain Macros and clicks, its commands, or what it does in a room.
---

# Macros and clicks (macros)

Category: tools. Records your clicks, plays them with a key and changes what each click does.

## Entry
:macros / :record / :macro <name>

## Commands
- `:macros`
- `:record`
- `:macro`
- `:stopmacro`

## Files
- `plugins/macros/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Macros and clicks does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("macros", "<command>", ...)`.
