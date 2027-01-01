---
name: plugin-furni-price
description: Furni price plugin for Rustbbo — Shows what the furni you click costs in the marketplace, in the shop and as an NFT. Use when Agent is asked to drive, mention or explain Furni price, its commands, or what it does in a room.
---

# Furni price (furni-price)

Category: trading. Shows what the furni you click costs in the marketplace, in the shop and as an NFT.

## Entry
panel Furni Prices, window Prices

## Commands
- (none; it works through panels, menus or clicking things)

## Files
- `plugins/furni-price/`

## How Agent uses it
Today Agent cannot run another plugin's commands (no interop API). When the player asks for something Furni price does, tell the player the exact command to type (or offer it as a chip). When the `Plugins` interop API lands, Agent will call `Plugins.invoke("furni-price", "<command>", ...)`.
