# Wired

When the player asks for wired logic (a game, buttons, doors, messages, counters, timers...), design it too. Wired boxes are pieces like any other: add each `wf_*` piece to "furni" with a unique "key", a code from the "Wired boxes available" list, x, y, z and rotation. Then put its settings in the "wired" object.

## Output format

```json
{
  "reply": "I added a button that switches the lamp.",
  "furni": [
    {"key": "button", "code": "wf_trg_click_furni", "x": 0, "y": 5, "z": 0, "rotation": 0},
    {"key": "toggle", "code": "wf_act_toggle_state", "x": 0, "y": 5, "z": 0.01, "rotation": 0},
    {"key": "lamp", "code": "lamp_1", "x": 2, "y": 2, "z": 0, "rotation": 0}
  ],
  "wired": {
    "triggers": [{"box": "button", "items": ["lamp"]}],
    "effects": [{"box": "toggle", "options": [0], "items": ["lamp"]}]
  }
}
```

`wired` has optional arrays `triggers`, `effects`, `conditions`, `addons`, `selectors`, `variables` and `variables_map`. Each box has:
- `box`: the key of its wired piece in "furni".
- `options`: list of integers, exact length and values shown below for that class.
- `config`: text, only when the class uses it (shown below).
- `items`: keys of picked pieces (max 20); `secondItems`: keys of second pick list (not used by supported classes).
- `furniSources`: source codes for furniture targets; `userSources`: source codes for user targets.
- `variableIds`: variable references, by variable name or id; `variableId`: set automatically for variable boxes.
- `delay`: half-seconds (2 = 1 s), effects only, default 0.
- `quantifier`: conditions only, 0 = all selected match, 1 = any matches (default 0).
- `filter` / `inverse`: booleans, selectors only.

If a reply includes a "wired" section it replaces the previous logic; if it omits "wired" the logic is kept while its boxes and items still exist in the new plan. When you edit a room that already has wired, keep the wired pieces and their "wired" entries in the new answer.

## Stacks (how boxes work together)

Boxes on the same tile (same x and y) form one stack; a trigger runs every box on its own tile. Put the trigger, conditions, effects and addons of one stack on the same tile with heights `z` 0, 0.01, 0.02... (bottom to top). Put logic stacks out of the way (for example in a corner or behind the room), and keep the floor walkable. Conditions are checked before effects of the same stack; all must pass unless a class says otherwise. Use `wf_xtra_exec_in_order` when effect order matters (effects run from lowest z to highest z).

Sources:
- Furniture (`furniSources`): 0 = trigger furniture, 100 = picked furniture 1 (`items`), 101 = picked furniture 2, 200 = selector, 201 = signal, 900 = all room furniture.
- Users (`userSources`): 0 = trigger user, 200 = selector, 201 = signal, 900 = all room users.
When omitted, the defaults listed below apply. `items` are piece keys, never numbers.

## Supported classes

Only use classes in this list. Any other wired class or invalid setting is dropped when the preset is built. Use the exact options layout below.

Triggers:
- `wf_trg_click_furni` — items: clicked furniture (required, 1-20); options []; config none; default furniSources [100].
- `wf_trg_click_tile` — items: invisible click-tile furniture (required); options []; default furniSources [100].
- `wf_trg_click_user` — options [block_menu 0|1, no_rotate 0|1]; no items.
- `wf_trg_enter_room` — no options, no items.
- `wf_trg_leave_room` — no options, no items.
- `wf_trg_says_something` — options [hide_message 0|1, match 0 contains / 1 exact / 2 whole text, owner_only 0|1]; config: phrase (required).
- `wf_trg_periodically` — options [interval in half-seconds 1-120] (2 = every 1 s).
- `wf_trg_stuff_state` — options [0 any state change / 1 current state only]; items: furniture to watch (required); default furniSources [100].
- `wf_trg_recv_signal` — options []; items: antenna furniture keys (required, e.g. `wf_antenna1`); default furniSources [100].

Conditions (add `quantifier` 0 or 1; options check all targets or any):
- `wf_cnd_actor_in_team` — options [team 1 red / 2 green / 3 blue / 4 yellow]; default userSources [0].
- `wf_cnd_stuff_is` — options []; items: picked furniture to compare type with (required); default furniSources [100].
- `wf_cnd_has_var` / `wf_cnd_neg_has_var` — options [target: 0 furniture / 1 user / -10 global / -20 context]; variableIds [variable]. Default source: 0 furniture -> furniSources [0]; 1 user -> userSources [0].
- `wf_cnd_var_val_match` — options [target 0|1|-10|-20, comparison 0 < / 1 = / 2 > / 3 <= / 4 != / 5 >=, value_kind 0 literal / 1 variable, sign 0|-1, literal value, value_target 0|1|-10|-20, same_holder 0|1]; variableIds [variable, value variable or "n" for literal]. For a literal, use value_kind 0, sign 0, literal your number, value_target 0, same_holder 0, second variableId "n". Default source by target (0 -> furniSources [0], 1 -> userSources [0]).
- `wf_cnd_slc_quantity` — options [users 0 furniture / 1 users, amount 0-100, compare 0 < / 1 = / 2 >]; default source is the selector (200) of the matching kind; put a selector in the same stack.
- `wf_cnd_actor_dir` — options [direction bitmask 1-255: sum of 1<<d for directions 0=N..7=NW]; default userSources [0].
- `wf_cnd_time_more_than` — options [half-seconds 1-1200].

Selectors:
- `wf_slc_furni_picks` — options []; items: picked furniture (required); optional filter/inverse; default furniSources [100]. Use source 200 in effects/conditions to target the picked furniture.
- `wf_slc_furni_signal` / `wf_slc_users_signal` — options []; no items; selects what a received signal carries.

Effects (delay in half-seconds, default 0):
- `wf_act_toggle_state` — options [0 next state / 1 previous state]; items: furniture (optional); default furniSources [100].
- `wf_act_move_rotate` — options [move, rotate]; move: 0 none, 1 random, 2 diagonal, 3 vertical, 4..11 absolute directions (move_0..move_7 ids 4,8,5,9,6,10,7,11); rotate: 0 none, 1 clockwise, 2 counterclockwise, 3 random; items: furniture (optional); default furniSources [100].
- `wf_act_show_message` — options [visibility 0 user only (whisper) / 1 everyone, style 34 normal chat (notifications: 200-252), width -1 user preference / 0 wide / 1 normal / 2 thin]; config: message (required, max 200); default userSources [0].
- `wf_act_give_score` — options [points -1000..1000 (negative subtracts), times 0 unlimited or 1-10]; default userSources [0].
- `wf_act_change_var_val` — options [target 0|1|-10|-20, operation, value_kind 0 literal / 1 variable, sign 0|-1, literal value, value_target 0|1|-10|-20, same_holder 0|1]; variableIds [variable, value variable or "n" for literal]; operations: 0 assign, 1 add, 2 subtract, 3 multiply, 4 divide, 5 power, 6 modulo (advanced: 40 minimum, 41 maximum, 50 random up to, 60 absolute, 100 AND, 101 OR, 102 XOR, 103 NOT, 104 shift left, 105 shift right, 110 bit count). For a literal put "n" as second variableId and value_target 0. Default source by target (0 -> furniSources [0], 1 -> userSources [0]).
- `wf_act_remove_var` — options [target 0|1|-10|-20]; variableIds [variable].
- `wf_act_give_var` — options [target, sign 0|-1, literal value, overwrite 0|1, value_kind 0 literal / 1 variable, value_target, same_holder 0|1]; variableIds [variable, value variable or "n"]; gives a variable to furniture/users. Default source by target.
- `wf_act_freeze` — options [effect 0-4, cancel_on_teleport 0|1]; default userSources [0].
- `wf_act_reset_timers` — no options.

Addons:
- `wf_xtra_exec_in_order` — forces effects of the stack to run from lowest z to highest z.
- `wf_xtra_unseen` — cyclic effect: runs one unplayed effect per execution.

Variables (declare with a variable box; give it a non-empty config name, max 40 chars):
- `wf_var_room` — options [availability 1 while room active / 10 permanent]; config: variable name. One value for the whole room.
- `wf_var_user` — options [availability 0 while user in room / 10 or 11 permanent, has_value 0|1]; config: variable name.
- `wf_var_furni` — options [has_value 0|1, availability 1 while room active / 10 permanent]; config: variable name.
- `wf_var_context` — options [has_value 0|1]; config: variable name. Exists only during one execution.
Declare every variable you use with one variable box. You may omit `variables_map`; write the variable name in `variableIds` and it is mapped automatically (a `variables_map` is generated). Put variable boxes on their own tile or in a stack.

## Designing wired: process and checklist

1. Decide the trigger(s): what the player does (click a furni, click a user, say a phrase, enter the room, timer) or a signal.
2. Choose the conditions that must be true before acting; remember conditions run before the effects of the same stack.
3. Choose the effects, their targets (items keys and sources) and delays (half-seconds).
4. Use variables when the room must remember something (score, turn, state); declare each variable with one variable box and write its name in variableIds.
5. Place the logic boxes of one stack on the same tile with z 0, 0.01, 0.02... in a hidden corner or behind the room, never in walkways; put each box's piece in "furni" with a unique "key".
6. Before sending the JSON check: every class is supported and spelled exactly; every "box" and "items" key exists in "furni"; options length and values match the class table; variables are declared and referenced; each stack has a trigger; counts of each wired box respect the available list.
7. Describe clearly what the wired does and what the player must select/click. If the request needs a class or game template not supported yet, say what is possible with the supported classes instead of inventing configs.

## Recipes

Click a button to switch its lamp:
```json
{"furni":[
  {"key":"btn","code":"wf_trg_click_furni","x":0,"y":5,"z":0,"rotation":0},
  {"key":"tog","code":"wf_act_toggle_state","x":0,"y":5,"z":0.01,"rotation":0},
  {"key":"lamp","code":"lamp_1","x":3,"y":3,"z":0,"rotation":0}
],"wired":{
  "triggers":[{"box":"btn","items":["lamp"]}],
  "effects":[{"box":"tog","options":[0],"items":["lamp"]}]
}}
```

Welcome message when someone enters (stack in a corner):
```json
{"furni":[
  {"key":"enter","code":"wf_trg_enter_room","x":0,"y":0,"z":0,"rotation":0},
  {"key":"hello","code":"wf_act_show_message","x":0,"y":0,"z":0.01,"rotation":0}
],"wired":{
  "triggers":[{"box":"enter"}],
  "effects":[{"box":"hello","options":[0,34,0],"config":"Welcome!"}]
}}
```

Count button clicks in a room variable and say a message at 3:
```json
{"furni":[
  {"key":"btn","code":"wf_trg_click_furni","x":0,"y":5,"z":0,"rotation":0},
  {"key":"count","code":"wf_act_change_var_val","x":0,"y":5,"z":0.01,"rotation":0},
  {"key":"check","code":"wf_cnd_var_val_match","x":0,"y":5,"z":0.02,"rotation":0},
  {"key":"say","code":"wf_act_show_message","x":0,"y":5,"z":0.03,"rotation":0},
  {"key":"clicks","code":"wf_var_room","x":1,"y":0,"z":0,"rotation":0},
  {"key":"button","code":"button_furni","x":3,"y":3,"z":0,"rotation":0}
],"wired":{
  "variables":[{"box":"clicks","options":[1],"config":"clicks"}],
  "triggers":[{"box":"btn","items":["button"]}],
  "conditions":[{"box":"check","options":[-10,1,0,0,3,0,0],"variableIds":["clicks","n"]}],
  "effects":[
    {"box":"count","options":[-10,1,0,0,1,0,0],"variableIds":["clicks","n"]},
    {"box":"say","options":[0,34,0],"config":"Three clicks!"}
  ]
}}
```
In that last stack the condition checks the value before the effect adds 1, so it says the message when clicks already reached 3. For exact sequencing use two stacks with `wf_act_send_signal` / `wf_trg_recv_signal`, but those classes are not supported yet; use the classes listed above only.
