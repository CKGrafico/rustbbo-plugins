---
name: plugin-presets
description: Presets plugin for Rustbbo — Save parts of a room with their wired and build them again in another room. Use when Agent is asked to drive, mention or explain Presets, its commands, or what it does in a room.
---

# Presets (presets)

Category: building. Save parts of a room with their wired and build them again in another room.

## Entry
:presets (window + toolbar)

## Commands
- `:presets`
- `:ip`
- `:ep`
- `:abort`

## Files
- `plugins/presets/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Presets does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("presets", "<command>", ...)`.
