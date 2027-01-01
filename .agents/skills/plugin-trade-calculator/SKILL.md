---
name: plugin-trade-calculator
description: Trade calculator plugin for Rustbbo — What each side of a trade is worth, in credits. Use when Agent is asked to drive, mention or explain Trade calculator, its commands, or what it does in a room.
---

# Trade calculator (trade-calculator)

Category: trading. What each side of a trade is worth, in credits.

## Entry
:trade-value, panel Side Trade calculator

## Commands
- `:trade-value`
- `:calculadora`

## Files
- `plugins/trade-calculator/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Trade calculator does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("trade-calculator", "<command>", ...)`.
