---
name: plugins-ecosystem
description: Map of every Rustbbo plugin in rustbbo-plugins — what each does, its commands and how Agent can use it. Use when Agent is asked to drive, mention, explain or find a plugin, or to know which plugin does something.
---
# Rustbbo plugins ecosystem

One skill per plugin lives beside this one: `plugin-<id>/SKILL.md`.

- **Presets** (`presets`, building): Save parts of a room with their wired and build them again in another room. — `:presets`, `:ip`, `:ep`, `:abort`
- **Ezbuilder** (`easy-build`, building): Export and import room presets, move or pick up a group of furni, and replace items with a single piece or a pattern. — `:ez`, `:easybuilder`, `:ezbuilder`, `:abort`
- **BuildKit** (`buildkit`, building): Tools to build rooms: exact values for each furni, and a quick bar with the ones you use most. — no chat commands
- **Robosort** (`robosort`, building): Sorts your wired stacks (needs rights over the wired). — `:robosort`, `:sort all`, `:sort`, `:up 2`, `:down 2`, `:left`, `:right`, `:undo`, `:abort`
- **Furni price** (`furni-price`, trading): Shows what the furni you click costs in the marketplace, in the shop and as an NFT. — no chat commands
- **Marketplace alert** (`market-watch`, trading): What a furni is worth and when somebody sells it for the price you want. — `:market-alert`, `:alerta-feira`, `:alerta-mercadillo`
- **Trade calculator** (`trade-calculator`, trading): What each side of a trade is worth, in credits. — `:trade-value`, `:calculadora`
- **Trax Machine** (`trax-machine`, tools): An editor of Trax songs, as the one of the sound machine. — `:trax`
- **Macros and clicks** (`macros`, tools): Records your clicks, plays them with a key and changes what each click does. — `:macros`, `:record`, `:macro`, `:stopmacro`
- **Energy saver** (`energy-saver`, tools): Caps the game at 30 FPS during use and 5 FPS when away and idle; max mode also reduces effects. — `:eco`, `:ecomax`
- **HPlus** (`hplus`, tools): Interface window for settings and customisations: clone looks, chat filters, hotkeys, guards, room view, appearance, orders, quests, numbers, Mpu and totem. — `:hplus`, `:looks`
- **Message Logger** (`message-logger`, chat): Keeps the chat around you and your whispers, sends them to your Discord, and lets you search them by day. — `:logger`
- **Word alert** (`word-alert`, chat): Alerts you when somebody writes the words you set. — `:alert-words`, `:alerta`
- **Easy Interaction** (`easy-interaction`, chat): When somebody writes a command like :life or a link, click it to send/open it (and Ctrl/Shift for the reverse/copy). — no chat commands
- **Friend folders** (`friend-folders`, people): Puts the friends of the bottom bar in folders that open and close. — `:folders`, `:carpetas`

## Rule for Agent
Agent never sends chat messages. Until a `Plugins` interop API exists, it cannot invoke another plugin. It names the plugin and prints the exact `:command` for the player to run, or offers it as a clickable chip. Future: `Plugins.invoke(id, command, args)`.
