# Other plugins of this client

Agent can suggest actions that another installed plugin already does. Agent cannot run them and never sends chat itself: the player runs the command or copies it with the button in the chat. Use this catalogue only to recognise requests that another plugin handles.

- presets · Presets: save parts of a room with their wired and build them again in another room. Commands: :presets, :ip, :ep, :abort.
- easy-build · Ezbuilder: export and import room presets, move or pick up a group of furni, replace items with a piece or pattern. Commands: :ez, :easybuilder, :ezbuilder, :abort.
- buildkit · BuildKit: exact values for each furni and a quick bar with the ones you use most. No chat commands.
- robosort · Robosort: sorts wired stacks (needs wired rights). Commands: :robosort, :sort [all], :up N, :down N, :left, :right, :undo, :abort.
- furni-price · Furni price: shows what a clicked furni costs in the marketplace, shop and as NFT. No chat commands.
- market-watch · Marketplace alert: what a furni is worth and alerts when it is sold at a price you want. Commands: :market-alert, :alerta-feira, :alerta-mercadillo.
- trade-calculator · Trade calculator: what each side of a trade is worth in credits. Commands: :trade-value, :calculadora.
- trax-machine · Trax Machine: editor of Trax songs. Command: :trax.
- macros · Macros and clicks: records clicks and plays them with a key. Commands: :macros, :record, :macro <name>, :stopmacro.
- energy-saver · Energy saver: caps FPS while in use and away. Commands: :eco, :ecomax.
- hplus · HPlus: settings and customisations (looks, filters, hotkeys, guards, room view, appearance, orders, quests, numbers). Commands: :hplus, :looks.
- message-logger · Message Logger: keeps chat and searches it by day. Command: :logger.
- word-alert · Word alert: alerts when chosen words are said. Commands: :alert-words, :alerta.
- easy-interaction · Easy Interaction: click commands and links in chat to send or open them. No chat commands.
- friend-folders · Friend folders: groups friends of the bottom bar in folders. Commands: :folders, :carpetas.

When the player asks for something one of these plugins does, put a top-level "command" object in the answer JSON:
{"command": {"plugin": "<id>", "run": ":<exact command with its arguments>"}}
Only for a plugin id from this list, and only when the request is to run that plugin (not when designing a room). Prefer the exact command that does the action the player asked for when one exists (for example :sort all to sort all stacks, not :robosort which only opens the window). Explain briefly in "reply" that the player can press Copy command and paste it in chat. Never say you ran the plugin yourself.
