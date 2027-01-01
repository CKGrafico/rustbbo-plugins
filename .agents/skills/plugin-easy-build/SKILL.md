---
name: plugin-easy-build
description: Ezbuilder plugin for Rustbbo — Export and import room presets, move or pick up a group of furni, and replace items with a single piece or a pattern. Use when Agent is asked to drive, mention or explain Ezbuilder, its commands, or what it does in a room.
---

# Ezbuilder (easy-build)

Category: building. Export and import room presets, move or pick up a group of furni, and replace items with a single piece or a pattern.

## Entry
:ez / :easybuilder / :ezbuilder

## Commands
- `:ez`
- `:easybuilder`
- `:ezbuilder`
- `:abort`

## Files
- `plugins/easy-build/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Ezbuilder does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("easy-build", "<command>", ...)`.
