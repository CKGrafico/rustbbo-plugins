---
name: plugin-easy-interaction
description: Easy Interaction plugin for Rustbbo — When somebody writes a command like :life or a link, click it to send/open it (and Ctrl/Shift for the reverse/copy). Use when Agent is asked to drive, mention or explain Easy Interaction, its commands, or what it does in a room.
---

# Easy Interaction (easy-interaction)

Category: chat. When somebody writes a command like :life or a link, click it to send/open it (and Ctrl/Shift for the reverse/copy).

## Entry
no own commands; click commands/links in chat

## Commands
- (none; it works through panels, menus or clicking things)

## Files
- `plugins/easy-interaction/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Easy Interaction does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("easy-interaction", "<command>", ...)`.
