---
name: plugin-friend-folders
description: Friend folders plugin for Rustbbo — Puts the friends of the bottom bar in folders that open and close. Use when Agent is asked to drive, mention or explain Friend folders, its commands, or what it does in a room.
---

# Friend folders (friend-folders)

Category: people. Puts the friends of the bottom bar in folders that open and close.

## Entry
:folders / :carpetas, toolbar, menu Friend Put in a folder

## Commands
- `:folders`
- `:carpetas`

## Files
- `plugins/friend-folders/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Friend folders does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("friend-folders", "<command>", ...)`.
