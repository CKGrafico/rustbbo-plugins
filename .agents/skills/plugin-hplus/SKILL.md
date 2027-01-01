---
name: plugin-hplus
description: HPlus plugin for Rustbbo — Interface window for settings and customisations: clone looks, chat filters, hotkeys, guards, room view, appearance, orders, quests, numbers, Mpu and totem. Use when Agent is asked to drive, mention or explain HPlus, its commands, or what it does in a room.
---

# HPlus (hplus)

Category: tools. Interface window for settings and customisations: clone looks, chat filters, hotkeys, guards, room view, appearance, orders, quests, numbers, Mpu and totem.

## Entry
:hplus / :looks (toolbar HPlus Tools)

## Commands
- `:hplus`
- `:looks`

## Files
- `plugins/hplus/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something HPlus does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("hplus", "<command>", ...)`.
