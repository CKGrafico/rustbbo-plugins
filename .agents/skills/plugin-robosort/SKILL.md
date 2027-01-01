---
name: plugin-robosort
description: Robosort plugin for Rustbbo — Sorts your wired stacks (needs rights over the wired). Use when Agent is asked to drive, mention or explain Robosort, its commands, or what it does in a room.
---

# Robosort (robosort)

Category: building. Sorts your wired stacks (needs rights over the wired).

## Entry
:robosort / :sort [all]

## Commands
- `:robosort`
- `:sort all`
- `:sort`
- `:up 2`
- `:down 2`
- `:left`
- `:right`
- `:undo`
- `:abort`

## Files
- `plugins/robosort/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Robosort does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("robosort", "<command>", ...)`.
