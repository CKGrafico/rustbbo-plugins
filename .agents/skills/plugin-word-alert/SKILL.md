---
name: plugin-word-alert
description: Word alert plugin for Rustbbo — Alerts you when somebody writes the words you set. Use when Agent is asked to drive, mention or explain Word alert, its commands, or what it does in a room.
---

# Word alert (word-alert)

Category: chat. Alerts you when somebody writes the words you set.

## Entry
:alert-words / :alerta

## Commands
- `:alert-words`
- `:alerta`

## Files
- `plugins/word-alert/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Word alert does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("word-alert", "<command>", ...)`.
