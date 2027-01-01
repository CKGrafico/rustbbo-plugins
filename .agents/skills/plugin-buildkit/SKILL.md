---
name: plugin-buildkit
description: BuildKit plugin for Rustbbo — Tools to build rooms: exact values for each furni, and a quick bar with the ones you use most. Use when Agent is asked to drive, mention or explain BuildKit, its commands, or what it does in a room.
---

# BuildKit (buildkit)

Category: building. Tools to build rooms: exact values for each furni, and a quick bar with the ones you use most.

## Entry
window Choose a furni, panel Furni BuildKit, panel Bottom Quick bar, menu Furni Add to the bar

## Commands
- (none; it works through panels, menus or clicking things)

## Files
- `plugins/buildkit/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something BuildKit does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("buildkit", "<command>", ...)`.
