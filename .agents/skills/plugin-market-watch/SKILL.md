---
name: plugin-market-watch
description: Marketplace alert plugin for Rustbbo — What a furni is worth and when somebody sells it for the price you want. Use when Agent is asked to drive, mention or explain Marketplace alert, its commands, or what it does in a room.
---

# Marketplace alert (market-watch)

Category: trading. What a furni is worth and when somebody sells it for the price you want.

## Entry
:market-alert, toolbar, panel Furni Marketplace

## Commands
- `:market-alert`
- `:alerta-feira`
- `:alerta-mercadillo`

## Files
- `plugins/market-watch/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Marketplace alert does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("market-watch", "<command>", ...)`.
