# Agent

Designs your room with AI in a chat, shows the plan as blueprints in the room and copies it as a preset for **Ezbuilder** or **Presets**. It also plans wired logic, edits the room floor, answers marketplace price questions, and uses shared tools from the other installed plugins when the player allows it.

Made by CKGrafico. Needs Rustbbo with the plugins API and the `ai`, `inventory`, `clipboard`, `shop` and `floor` permissions. The AI connection and the keys live in Rustbbo: the player connects the service in AI for plugins and Agent never sees a key.

## What it does

1. Open the chat with the bot icon in the bottom bar or with `:agent`.
2. Choose an AI in **AI for plugins** the first time. Open **Settings** on the left to change the bot look or what Agent may read.
3. Tell the bot what you want, for example *a cosy reading corner with what I have*, or click one of the suggested prompts.
4. Agent sends the conversation, the room size and a compact list of the furniture in the room (and of your inventory and the furniture the Builders Club lends in the room, if you allow them) to the AI chosen in Rustbbo. The conversation is remembered, so you can refine the room: *move that chair to the corner*, *raise everything 2 blocks*, *put a lamp on the table*.
5. You can also ask questions: *how much is that dragon worth?*, *how many plants like this one are for sale now?*. Agent asks the hotel marketplace for the prices and offers of that piece and answers with the data.
6. The answer is validated: only furniture that exists in the room or in your inventory, inside the room, with no more pieces than you have and with its height. Pieces that cannot be placed are left out and counted. Questions that do not change the layout keep the current plan.
7. The chat is made of cards: message bubbles, suggestion chips, plan summary (pieces, wired boxes, variables), wired results, marketplace cards with a small sales chart and table and floor preview cards.
8. **Wired**: ask for a button, a sign, a counter or a small game and Agent adds the wired boxes and their settings to the G-Presets JSON (35 supported classes with variables, conditions, selectors and effects).
9. **Floor**: ask for a raised platform, a pool or a new shape and Agent shows a preview card; you open the floor editor, preview and save it with buttons in the chat.
10. **Marketplace and shop**: ask how much a furni is worth, or point at one in the room with the pointer, and Agent shows average, lowest, offers and recent sales as a card. Ask where to buy it and an **Open in shop** button opens its shop page. Ask how much your room is worth and Agent prices the room furniture and shows the estimated total with a table.
11. **Other plugins**: other plugins can share tools with `#[tool(shared)]`. Agent uses them directly when they are offered to its talk; the player accepts each pair of plugins and the tool runs in the owner plugin with its permissions.
12. The plan is shown in the chat and as **blueprint furniture in the room**, only for you: you see it before building it. The bot skips/blinks while idle and shows little dots while thinking.
13. **Copy preset** copies a G-Presets JSON (with heights in `z`). Asking to save it (for example "save it as bar.json") writes `bar.json` in this plugin's folder (`agent.data`). Use **Ezbuilder -> Library -> From clipboard** and paste it, or leave the file in `presets.data` and restart for **Presets**.

Agent never moves, uses, places or picks up anything, and never speaks, walks or trades. The builders do that, with their own checks and your rights.

## Settings (fold at the top of the chat)

- **Include my inventory**: sends the codes, names, sizes and counts of your inventory. Off: only the room is sent.
- **Include Builders Club**: sends the codes, names and sizes of the furniture the Builders Club lends in the room. Default on.
- **Bot shape**: Circle, Squircle, Pebble or Hexagon (like the botijo editor). Default Circle.
- **Bot colour**: Mint, Sky, Cobalt, Lilac, Bubblegum, Cherry, Honey or Lime, with a soft gradient. Default Mint.
- **Show as blueprints**: shows or hides the proposed furniture in the room.
- **Prompt**: the extra instructions you want Agent to follow in every chat.

The bot is drawn in code (no image assets): it floats, blinks and looks around; while thinking it cycles through four loading animations (bouncing dots, orbit spinner, pulse ring, scanning look with orbiting dots), celebrates with a hop and happy eyes when an answer arrives, and shows a red pulse when something fails.

## Current limits

- Floor furniture only, without wall items or furni colours. Height (`z`), wired and floor plans are supported.
- Selling or relisting marketplace offers waits for the proposed `market_offer` client API; Agent only reads prices today.
- It needs a room and at least one piece of furniture to design with.
- The floating circular button and movable overlay of web widgets is not part of the Rustbbo plugins API yet: the bot lives in the bottom bar and its chat opens as a client window.

## Skills

Agent does not hardcode other plugins. Shared tools come from the installed plugins through `#[tool(shared)]`, and `src/plugins.md` only explains how to use them.

## Development

```
cargo plugin check
cargo plugin dev
```


## Model skills

The model is trained with focused skill documents that are compiled into its prompt: `src/guide.md` (output contract), `src/design.md` (room design playbook and archetypes), `src/furni.md` (furniture knowledge rules) and `src/furni_db.rs` (the embedded furniture index that adds each piece's exact description, colours, tags, size, rotations and states to the prompt), `src/market.md` (marketplace and shop rules), `src/wired.md` (wired catalogue, recipes and checklist) and `src/plugins.md` (how to use shared tools from other plugins). `docs/agent-evals.md` lists the quality scenarios checked in demo before changing them.

## Sources

Furniture and wired knowledge draws on these international fan sites (listed in Settings):

- https://wiredsnippets.com/ — WiredSnippets, wired guides, overviews and interactive courses
- https://habboxwiki.com/ — Habbox Wiki, furni listings and catalogs
- https://www.habbone.fr/furnidex — HabbOne Furnidex, every furni across the hotels
- https://www.habbone.fr/wiki/wired — HabbOne WIRED Wiki, every wired box, its settings and behaviour
- https://www.habbobites.com/articles/wired-guides — HabboBites Wired Guides
- https://www.easywired.de/ — EASYWIRED, German wired tutorials and articles
- https://habborator.org/furniture/ — Habborator Furniture Charts

Furniture descriptions, colours, tags and states come from the furniture index shared by cebolla1 (compacted into `src/furni_index.tsv`).
