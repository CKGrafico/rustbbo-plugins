---
name: plugin-energy-saver
description: Energy saver plugin for Rustbbo — Caps the game at 30 FPS during use and 5 FPS when away and idle; max mode also reduces effects. Use when Agent is asked to drive, mention or explain Energy saver, its commands, or what it does in a room.
---

# Energy saver (energy-saver)

Category: tools. Caps the game at 30 FPS during use and 5 FPS when away and idle; max mode also reduces effects.

## Entry
:eco / :ecomax

## Commands
- `:eco`
- `:ecomax`

## Files
- `plugins/energy-saver/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Energy saver does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("energy-saver", "<command>", ...)`.
