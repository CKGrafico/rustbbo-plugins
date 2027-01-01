# Rustbbo plugins — commands registry

Generated from each plugin's `#[command]`/`#[window]`/`#[panel]`/`#[toolbar]` attributes and READMEs.

## Presets (`presets`)

Save parts of a room with their wired and build them again in another room.

- Entry: :presets (window + toolbar)
- Commands: `:presets`, `:ip`, `:ep`, `:abort`

## Ezbuilder (`easy-build`)

Export and import room presets, move or pick up a group of furni, and replace items with a single piece or a pattern.

- Entry: :ez / :easybuilder / :ezbuilder
- Commands: `:ez`, `:easybuilder`, `:ezbuilder`, `:abort`

## BuildKit (`buildkit`)

Tools to build rooms: exact values for each furni, and a quick bar with the ones you use most.

- Entry: window Choose a furni, panel Furni BuildKit, panel Bottom Quick bar, menu Furni Add to the bar
- Commands: none

## Robosort (`robosort`)

Sorts your wired stacks (needs rights over the wired).

- Entry: :robosort / :sort [all]
- Commands: `:robosort`, `:sort all`, `:sort`, `:up 2`, `:down 2`, `:left`, `:right`, `:undo`, `:abort`

## Furni price (`furni-price`)

Shows what the furni you click costs in the marketplace, in the shop and as an NFT.

- Entry: panel Furni Prices, window Prices
- Commands: none

## Marketplace alert (`market-watch`)

What a furni is worth and when somebody sells it for the price you want.

- Entry: :market-alert, toolbar, panel Furni Marketplace
- Commands: `:market-alert`, `:alerta-feira`, `:alerta-mercadillo`

## Trade calculator (`trade-calculator`)

What each side of a trade is worth, in credits.

- Entry: :trade-value, panel Side Trade calculator
- Commands: `:trade-value`, `:calculadora`

## Trax Machine (`trax-machine`)

An editor of Trax songs, as the one of the sound machine.

- Entry: :trax
- Commands: `:trax`

## Macros and clicks (`macros`)

Records your clicks, plays them with a key and changes what each click does.

- Entry: :macros / :record / :macro <name>
- Commands: `:macros`, `:record`, `:macro`, `:stopmacro`

## Energy saver (`energy-saver`)

Caps the game at 30 FPS during use and 5 FPS when away and idle; max mode also reduces effects.

- Entry: :eco / :ecomax
- Commands: `:eco`, `:ecomax`

## HPlus (`hplus`)

Interface window for settings and customisations: clone looks, chat filters, hotkeys, guards, room view, appearance, orders, quests, numbers, Mpu and totem.

- Entry: :hplus / :looks (toolbar HPlus Tools)
- Commands: `:hplus`, `:looks`

## Message Logger (`message-logger`)

Keeps the chat around you and your whispers, sends them to your Discord, and lets you search them by day.

- Entry: :logger, toolbar, menu User Search their logs
- Commands: `:logger`

## Word alert (`word-alert`)

Alerts you when somebody writes the words you set.

- Entry: :alert-words / :alerta
- Commands: `:alert-words`, `:alerta`

## Easy Interaction (`easy-interaction`)

When somebody writes a command like :life or a link, click it to send/open it (and Ctrl/Shift for the reverse/copy).

- Entry: no own commands; click commands/links in chat
- Commands: none

## Friend folders (`friend-folders`)

Puts the friends of the bottom bar in folders that open and close.

- Entry: :folders / :carpetas, toolbar, menu Friend Put in a folder
- Commands: `:folders`, `:carpetas`

## Agent (`agent`)

- Entry: `:agent` (window + toolbar), `:agent-ask <words>`
- Commands: `:agent`, `:agent-ask`
