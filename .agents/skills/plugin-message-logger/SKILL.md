---
name: plugin-message-logger
description: Message Logger plugin for Rustbbo — Keeps the chat around you and your whispers, sends them to your Discord, and lets you search them by day. Use when Agent is asked to drive, mention or explain Message Logger, its commands, or what it does in a room.
---

# Message Logger (message-logger)

Category: chat. Keeps the chat around you and your whispers, sends them to your Discord, and lets you search them by day.

## Entry
:logger, toolbar, menu User Search their logs

## Commands
- `:logger`

## Files
- `plugins/message-logger/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Message Logger does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("message-logger", "<command>", ...)`.
