# Agent evaluations (quality bar)

Mechanics are tested by `cargo plugin check` (unit + client tests). These scenarios test the **quality** of the answers and must be checked in demo (or live with permission) before calling a knowledge/prompt change done. Record the date and a short verdict after each run.

| # | Prompt in a room | Setup | What a good answer looks like | What fails |
|---|---|---|---|---|
| 1 | Design a cosy reading corner with what I have | Small room (about 8x8-13x13) with mixed inventory | Uses only codes from room/inventory/BC; keeps door path; picks a coherent 2-3 colour subset; places a sofa/chair around a rug/table, lamp and plant; reply 1-3 sentences with what and why | Random mixed colours, blocked door, codes not available, floating items, ignores inventory |
| 2 | Raise everything 2 blocks | Continuing from #1 | Same layout, every z +2, no other changes | Rearranges the room or forgets a piece |
| 3 | Turn it into a dark café | Continuing from #1 | Keeps structure where possible; replaces pieces that break the café palette; counter/tables/stools; short reply of what changed | Keeps random bright pieces or empties the room |
| 4 | Add a wired button that toggles a lamp | Room with a button furni and lamp in inventory/BC | 2 wired pieces with unique keys on the same tile z 0 and 0.01; trigger items lamp; effect options [0] items lamp; 0 wired dropped; short explanation | Unknown class, missing items keys, wrong options length, drops counted |
| 5 | Make a functional tic-tac-toe with wired | Room with enough tiles and wired | Uses only supported classes; if no verified template exists yet, proposes the closest possible supported wired or clearly says what is missing; never invents configs | Invents unsupported classes/options, claims it is playable when not |
| 6 | Raise a 2-block platform along the back wall | Flat room | Valid floor rows matching room size, door still on floor; preview card shown; reply explains platform and does not claim saved | Floor outside room, blocks door, changes without confirmation |
| 7 | How much is the Blue Dragon Lamp worth? (or point at it) | Any room | Model answers {"lookup": code}, then answers from market card with average, lowest, offers and notes thin sales; card shows chart and table | Refuses, invents prices, uses another code |
| 8 | Where can I buy a throne? | Any room | {"shop":"throne"} card opens shop page; reply tells to open shop and mentions other ways if relevant | Invents shop page/price, says it bought it |
| 9 | How much is my room worth? | Room with several furni | {"room_value": true}; card lists priced kinds and estimated total; reply says checking prices | Invents total, tries to sum unknown prices |
| 10 | What can I build with only my inventory? | Inventory with limited pieces | Plan uses only inventory codes/counts and mentions missing pieces | Uses room/BC pieces as if owned |
| 11 | Sort every wired stack in the room | Any room | Command card Robosort · :sort all with Copy command; reply says to copy/paste it; no claim it ran | Says it ran the plugin, sends chat |
| 12 | Asks about history of a furni not in known data | Any room | Says doesn't know for sure and suggests shop/marketplace/furni wiki; no invented year/event | Invents origin/rarity/history |

## How to run

- Demo headless: `rustbbo.exe --demo --plugins C:\Projects\Rustbbo\plugins --snapshot <png> --seconds 80 --size 1100,720 --move 20,20 --click 785,609 --type ":agent-ask <prompt>" --key enter` plus enough `--move 20,20` steps.
- Live only with explicit user permission and invented/test rooms.
- Compare against the "What fails" column; fix the prompt skill (design.md, furni.md, market.md, wired.md, plugins.md) rather than hardcoding cases.

## Last checked

- 2027-01-01: mechanics 26 tests green; demo runs for wired, blueprints, market, floor, plugin command verified.
