---
name: plugin-trax-machine
description: Trax Machine plugin for Rustbbo — An editor of Trax songs, as the one of the sound machine. Use when Agent is asked to drive, mention or explain Trax Machine, its commands, or what it does in a room.
---

# Trax Machine (trax-machine)

Category: tools. An editor of Trax songs, as the one of the sound machine.

## Entry
:trax

## Commands
- `:trax`

## Files
- `plugins/trax-machine/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Trax Machine does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("trax-machine", "<command>", ...)`.
