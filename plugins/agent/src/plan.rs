use std::collections::BTreeMap;

use plugins::api::PluginInfo;
use serde::{Deserialize, Serialize};

use crate::wired::{self, Wired};

const MOST: usize = 120;
const MOST_FLOOR_SIDE: usize = 64;
const HIGHEST_FLOOR: i32 = 32;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Piece {
    pub key: Option<String>,
    pub code: String,
    pub x: i32,
    pub y: i32,
    pub z: f32,
    pub rotation: i32,
    pub state: i32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SuggestionAction {
    Run { command: String, words: String, line: String },
    Open { window: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub plugin: String,
    pub name: String,
    pub action: SuggestionAction,
}

impl Suggestion {
    pub fn label(&self) -> String {
        match &self.action {
            SuggestionAction::Run { line, .. } => format!("{} · {line}", self.name),
            SuggestionAction::Open { window } => format!("{} · {window}", self.name),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FloorProposal {
    pub rows: Vec<Vec<Option<u8>>>,
    pub door: Option<(i32, i32)>,
    pub door_direction: Option<i32>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Answer {
    reply: String,
    furni: Option<Vec<Piece>>,
    wired: Option<wired::Input>,
    lookup: Option<String>,
    command: Option<CommandInput>,
    floor: Option<FloorInput>,
    save: Option<String>,
    shop: Option<String>,
    room_value: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct CommandInput {
    plugin: String,
    run: Option<String>,
    window: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct FloorInput {
    rows: Option<Vec<Vec<Option<i32>>>>,
    door: Option<Vec<i32>>,
    door_direction: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parsed {
    pub reply: String,
    pub pieces: Option<Vec<Piece>>,
    pub wired: Option<Wired>,
    pub command: Option<Suggestion>,
    pub floor: Option<FloorProposal>,
    pub save: Option<String>,
    pub shop: Option<String>,
    pub room_value: bool,
    pub dropped: usize,
    pub missing: Vec<(String, i32)>,
    pub wired_dropped: usize,
}

fn json_part(text: &str) -> Option<&str> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then_some(&text[start..=end])
}

pub fn lookup_of(text: &str) -> Option<String> {
    let answer = json_part(text).and_then(|part| serde_json::from_str::<Answer>(part).ok())?;
    let item = answer.lookup?.trim().to_owned();
    (!item.is_empty()).then_some(item)
}

fn parse_command(input: Option<CommandInput>, plugins: &[PluginInfo]) -> Option<Suggestion> {
    let input = input?;
    let id = input.plugin.trim().to_lowercase();
    let plugin = plugins.iter().find(|plugin| plugin.id.eq_ignore_ascii_case(&id))?;
    let name = plugin.name.clone();
    if let Some(window) = input.window.as_deref().map(str::trim).filter(|window| !window.is_empty()) {
        if input.run.as_deref().is_some_and(|run| !run.trim().is_empty()) || !plugin.windows.iter().any(|known| known == window) {
            return None;
        }
        return Some(Suggestion { plugin: plugin.id.clone(), name, action: SuggestionAction::Open { window: window.to_owned() } });
    }
    let run = input.run?.trim().to_owned();
    let fits = run.starts_with(':') && run.chars().count() <= 80 && !run.chars().any(|letter| letter.is_control());
    if !fits {
        return None;
    }
    let line = run.trim_start_matches(':');
    let (command, words) = line.split_once(' ').unwrap_or((line, ""));
    let command = command.trim();
    if command.is_empty() {
        return None;
    }
    let known = plugin.commands.iter().find(|known| known.name.eq_ignore_ascii_case(command))?;
    Some(Suggestion {
        plugin: plugin.id.clone(),
        name,
        action: SuggestionAction::Run { command: known.name.clone(), words: words.trim().to_owned(), line: run },
    })
}

fn parse_floor(input: Option<FloorInput>) -> Option<FloorProposal> {
    let input = input?;
    let given = input.rows?;
    if given.is_empty() || given.len() > MOST_FLOOR_SIDE {
        return None;
    }
    let width = given.iter().map(Vec::len).max().unwrap_or(0);
    if width == 0 || width > MOST_FLOOR_SIDE {
        return None;
    }
    let mut rows = Vec::with_capacity(given.len());
    let mut any_floor = false;
    for row in &given {
        if row.len() > width {
            return None;
        }
        let mut out = Vec::with_capacity(width);
        for value in row {
            match value {
                None => out.push(None),
                Some(height) if (0..=HIGHEST_FLOOR).contains(height) => {
                    any_floor = true;
                    out.push(Some(*height as u8));
                }
                Some(_) => return None,
            }
        }
        while out.len() < width {
            out.push(None);
        }
        rows.push(out);
    }
    if !any_floor {
        return None;
    }
    let door = match input.door {
        Some(pair) if pair.len() == 2 => {
            let (x, y) = (pair[0], pair[1]);
            let inside = x >= 0
                && y >= 0
                && (y as usize) < rows.len()
                && (x as usize) < width
                && rows[y as usize][x as usize].is_some();
            if !inside {
                return None;
            }
            Some((x, y))
        }
        Some(_) => return None,
        None => None,
    };
    let door_direction = match input.door_direction {
        Some(direction) if (0..=7).contains(&direction) => Some(direction),
        Some(_) => return None,
        None => None,
    };
    Some(FloorProposal { rows, door, door_direction })
}

fn parse_shop(input: Option<String>) -> Option<String> {
    let code = input?.trim().to_owned();
    let valid = !code.is_empty()
        && code.len() <= 64
        && code.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-' | '*'));
    valid.then_some(code)
}

fn parse_save(input: Option<String>) -> Option<String> {
    let name = input?.trim().to_owned();
    let valid = !name.is_empty()
        && name.len() <= 48
        && name.ends_with(".json")
        && !name.starts_with('.')
        && name.chars().all(|letter| letter.is_ascii_alphanumeric() || matches!(letter, '-' | '_' | '.'));
    valid.then_some(name)
}

pub fn parse(text: &str, width: i32, length: i32, allowed: &BTreeMap<String, i32>, plugins: &[PluginInfo]) -> Parsed {
    let Some(answer) = json_part(text).and_then(|part| serde_json::from_str::<Answer>(part).ok()) else {
        return Parsed { reply: text.trim().to_owned(), ..Default::default() };
    };
    let reply = answer.reply.trim().to_owned();
    let command = parse_command(answer.command, plugins);
    let floor = parse_floor(answer.floor);
    let save = parse_save(answer.save);
    let shop = parse_shop(answer.shop);
    let room_value = answer.room_value.unwrap_or(false);
    let Some(given) = answer.furni else {
        return Parsed {
            reply,
            pieces: None,
            wired: None,
            command,
            floor,
            save,
            shop,
            room_value,
            dropped: 0,
            missing: Vec::new(),
            wired_dropped: 0,
        };
    };
    let mut used: BTreeMap<String, i32> = BTreeMap::new();
    let mut missing: BTreeMap<String, i32> = BTreeMap::new();
    let mut pieces = Vec::new();
    let mut dropped = 0usize;
    for piece in given {
        let code = piece.code.trim().to_owned();
        let rotation = piece.rotation.rem_euclid(8);
        let z = if piece.z.is_finite() { piece.z.clamp(0.0, 100.0) } else { 0.0 };
        let fits = !code.is_empty()
            && (0..width).contains(&piece.x)
            && (0..length).contains(&piece.y)
            && pieces.len() < MOST;
        let Some(limit) = allowed.get(&code).copied() else {
            dropped += 1;
            if !code.is_empty() {
                *missing.entry(code).or_default() += 1;
            }
            continue;
        };
        let already = used.get(&code).copied().unwrap_or(0);
        if !fits {
            dropped += 1;
            continue;
        }
        if already >= limit {
            dropped += 1;
            *missing.entry(code).or_default() += 1;
            continue;
        }
        used.insert(code.clone(), already + 1);
        let key = piece.key.map(|key| key.trim().to_owned()).filter(|key| !key.is_empty());
        pieces.push(Piece { key, code, x: piece.x, y: piece.y, z, rotation, state: piece.state.max(0) });
    }
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for piece in &mut pieces {
        if let Some(key) = piece.key.clone()
            && !seen.insert(key)
        {
            piece.key = None;
        }
    }
    let (wired, wired_dropped) = match answer.wired {
        Some(input) => {
            let (wired, failed) = wired::parse(&input, &pieces);
            (Some(wired), failed)
        }
        None => (None, 0),
    };
    Parsed {
        reply,
        pieces: Some(pieces),
        wired,
        command,
        floor,
        save,
        shop,
        room_value,
        dropped,
        missing: missing.into_iter().collect(),
        wired_dropped,
    }
}

fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            other => out.push(other),
        }
    }
    out
}

fn number(value: f32) -> String {
    if value == 0.0 {
        "0".to_owned()
    } else {
        format!("{value}")
    }
}

pub fn preset_json(pieces: &[Piece], wired: &Wired) -> String {
    let items: Vec<String> = pieces
        .iter()
        .enumerate()
        .map(|(at, piece)| {
            let state = if piece.state > 0 { format!(r#","state":"{}""#, piece.state) } else { String::new() };
            format!(
                r#"{{"id":{},"className":"{}","location":{{"x":{},"y":{},"z":{}}},"rotation":{}{}}}"#,
                at + 1,
                escaped(&piece.code),
                piece.x,
                piece.y,
                number(piece.z),
                piece.rotation,
                state
            )
        })
        .collect();
    let logic = wired::export_json(pieces, wired).unwrap_or_else(|| "{}".to_owned());
    format!(r#"{{"furni":[{}],"wired":{}}}"#, items.join(","), logic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugins::api::PluginCommand;

    fn allowed() -> BTreeMap<String, i32> {
        BTreeMap::from([("sofa_blue".to_owned(), 2), ("plant".to_owned(), 1)])
    }

    fn parse(text: &str, width: i32, length: i32, allowed: &BTreeMap<String, i32>) -> Parsed {
        super::parse(text, width, length, allowed, &[])
    }

    fn plugins() -> Vec<PluginInfo> {
        vec![
            PluginInfo {
                id: "robosort".to_owned(),
                name: "Robosort".to_owned(),
                commands: vec![PluginCommand { name: "sort".to_owned(), help: "Sorts".to_owned(), usage: ":sort <words>".to_owned() }],
                windows: vec!["Robosort".to_owned()],
                ..PluginInfo::default()
            },
            PluginInfo {
                id: "presets".to_owned(),
                name: "Presets".to_owned(),
                windows: vec!["Presets".to_owned()],
                ..PluginInfo::default()
            },
        ]
    }

    #[test]
    fn it_keeps_only_pieces_that_can_be_placed() {
        let text = r#"{"reply":"A cosy corner","furni":[
            {"code":"sofa_blue","x":1,"y":2,"z":0,"rotation":4},
            {"code":"sofa_blue","x":2,"y":2,"z":2,"rotation":6},
            {"code":"sofa_blue","x":3,"y":2,"rotation":0},
            {"code":"plant","x":9,"y":0,"rotation":0},
            {"code":"table","x":0,"y":0,"rotation":0}
        ]}"#;
        let parsed = parse(text, 6, 6, &allowed());
        assert_eq!(parsed.reply, "A cosy corner");
        let pieces = parsed.pieces.expect("a layout");
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0], Piece { key: None, code: "sofa_blue".to_owned(), x: 1, y: 2, z: 0.0, rotation: 4, state: 0 });
        assert_eq!(pieces[1].z, 2.0);
        assert_eq!(parsed.dropped, 3);
        assert_eq!(parsed.missing, vec![("sofa_blue".to_owned(), 1), ("table".to_owned(), 1)]);
    }

    #[test]
    fn a_reply_without_furni_keeps_the_plan() {
        let parsed = parse(r#"{"reply":"That is a blue sofa"}"#, 6, 6, &allowed());
        assert_eq!(parsed.reply, "That is a blue sofa");
        assert!(parsed.pieces.is_none());
        assert_eq!(parsed.dropped, 0);
    }

    #[test]
    fn it_reads_a_lookup_and_json_inside_fences() {
        let fenced = "Here you go:\n```json\n{\"lookup\":\"sofa_blue\"}\n```";
        assert_eq!(lookup_of(fenced).as_deref(), Some("sofa_blue"));
        assert_eq!(lookup_of(r#"{"reply":"hi","furni":[]}"#), None);
        let plain = parse("Just an idea", 6, 6, &allowed());
        assert_eq!(plain.reply, "Just an idea");
        assert!(plain.pieces.is_none());
    }

    #[test]
    fn wired_boxes_are_validated_and_exported_as_g_presets() {
        let allowed = BTreeMap::from([
            ("wf_trg_click_furni".to_owned(), 1),
            ("wf_act_toggle_state".to_owned(), 2),
            ("lamp_1".to_owned(), 1),
        ]);
        let text = r#"{"reply":"Button","furni":[
            {"key":"btn","code":"wf_trg_click_furni","x":0,"y":5,"rotation":0},
            {"key":"tog","code":"wf_act_toggle_state","x":0,"y":5,"z":0.01,"rotation":0},
            {"key":"lamp","code":"lamp_1","x":2,"y":2,"rotation":0},
            {"key":"tog2","code":"wf_act_toggle_state","x":1,"y":5,"rotation":0}
        ],"wired":{
            "triggers":[{"box":"btn","items":["lamp"]}],
            "effects":[
                {"box":"tog","options":[0],"items":["lamp"]},
                {"box":"tog2","options":[2],"items":["lamp"]},
                {"box":"missing","options":[0]},
                {"box":"btn","options":[]}
            ],
            "conditions":[{"box":"btn"}],
            "addons":[{"box":"lamp"}]
        }}"#;
        let parsed = parse(text, 6, 6, &allowed);
        assert_eq!(parsed.dropped, 0);
        assert_eq!(parsed.wired_dropped, 5);
        let pieces = parsed.pieces.clone().expect("pieces");
        assert_eq!(pieces[0].key.as_deref(), Some("btn"));
        let wired = parsed.wired.expect("wired");
        assert_eq!(wired.triggers.len(), 1);
        assert_eq!(wired.effects.len(), 1);
        let output = preset_json(&pieces, &wired);
        assert!(output.contains(r#""triggers":[{"wiredId":1,"options":[],"config":"","items":[3],"secondItems":[],"furniSources":[100],"userSources":[],"variableIds":[]}]"#), "{output}");
        assert!(output.contains(r#""effects":[{"wiredId":2,"options":[0],"config":"","items":[3],"secondItems":[],"furniSources":[100],"userSources":[],"variableIds":[],"delay":0}]"#), "{output}");
    }

    #[test]
    fn variables_are_declared_and_referenced_by_name() {
        let allowed = BTreeMap::from([
            ("wf_trg_click_furni".to_owned(), 1),
            ("wf_act_change_var_val".to_owned(), 1),
            ("wf_var_room".to_owned(), 1),
            ("button_furni".to_owned(), 1),
        ]);
        let text = r#"{"reply":"Counter","furni":[
            {"key":"btn","code":"wf_trg_click_furni","x":0,"y":5},
            {"key":"count","code":"wf_act_change_var_val","x":0,"y":5,"z":0.01},
            {"key":"button","code":"button_furni","x":3,"y":3},
            {"key":"clicks","code":"wf_var_room","x":1,"y":0}
        ],"wired":{
            "variables":[{"box":"clicks","options":[1],"config":"clicks"}],
            "triggers":[{"box":"btn","items":["button"]}],
            "effects":[{"box":"count","options":[-10,1,0,0,1,0,0],"variableIds":["clicks","n"]}]
        }}"#;
        let parsed = parse(text, 6, 6, &allowed);
        let pieces = parsed.pieces.clone().expect("pieces");
        let wired = parsed.wired.clone().expect("wired");
        assert_eq!(parsed.wired_dropped, 0);
        assert_eq!(wired.variables_map.get("clicks").map(String::as_str), Some("1"));
        assert_eq!(wired.variables[0].variable_id.as_deref(), Some("1"));
        assert_eq!(wired.effects[0].variable_ids, vec!["1".to_owned(), "n".to_owned()]);
        assert_eq!(wired.effects[0].furni_sources, Vec::<i32>::new());
        let output = preset_json(&pieces, &wired);
        assert!(output.contains(r#""variables":[{"wiredId":4,"options":[1],"config":"clicks","items":[],"secondItems":[],"furniSources":[],"userSources":[],"variableIds":[],"variableId":"1"}]"#), "{output}");
        assert!(output.contains(r#""variableIds":["1","n"]"#), "{output}");
        assert!(output.contains(r#""variables_map":{"clicks":"1"}"#), "{output}");
        let kept = wired.prune(&pieces);
        assert_eq!(kept.variables_map, wired.variables_map);
        let without = &pieces[..2];
        let pruned = wired.prune(without);
        assert_eq!(pruned.boxes(), 0);
        assert!(pruned.variables_map.is_empty());
    }

    #[test]
    fn a_suggested_command_is_checked_against_the_discovered_plugins() {
        let plugins = plugins();
        let parsed = super::parse(
            r#"{"reply":"Use Robosort","command":{"plugin":"robosort","run":":sort all"}}"#,
            6,
            6,
            &allowed(),
            &plugins,
        );
        assert!(parsed.pieces.is_none());
        assert_eq!(
            parsed.command,
            Some(Suggestion {
                plugin: "robosort".to_owned(),
                name: "Robosort".to_owned(),
                action: SuggestionAction::Run { command: "sort".to_owned(), words: "all".to_owned(), line: ":sort all".to_owned() },
            })
        );
        let opened = super::parse(r#"{"reply":"Open Presets","command":{"plugin":"presets","window":"Presets"}}"#, 6, 6, &allowed(), &plugins);
        assert_eq!(
            opened.command,
            Some(Suggestion {
                plugin: "presets".to_owned(),
                name: "Presets".to_owned(),
                action: SuggestionAction::Open { window: "Presets".to_owned() },
            })
        );
        let unknown = super::parse(r#"{"reply":"x","command":{"plugin":"nope","run":":sort"}}"#, 6, 6, &allowed(), &plugins);
        assert!(unknown.command.is_none());
        let no_command = super::parse(r#"{"reply":"x","command":{"plugin":"presets","run":":sort"}}"#, 6, 6, &allowed(), &plugins);
        assert!(no_command.command.is_none());
        let plain = super::parse(r#"{"reply":"x","command":{"plugin":"presets","run":"sort"}}"#, 6, 6, &allowed(), &plugins);
        assert!(plain.command.is_none());
        let broken = super::parse(r#"{"reply":"x","command":{"plugin":"presets","run":":sort\nall"}}"#, 6, 6, &allowed(), &plugins);
        assert!(broken.command.is_none());
        let no_window = super::parse(r#"{"reply":"x","command":{"plugin":"presets","window":"Other"}}"#, 6, 6, &allowed(), &plugins);
        assert!(no_window.command.is_none());
        let both = super::parse(
            r#"{"reply":"x","command":{"plugin":"presets","run":":sort","window":"Presets"}}"#,
            6,
            6,
            &allowed(),
            &plugins,
        );
        assert!(both.command.is_none());
    }

    #[test]
    fn a_floor_plan_is_checked_and_padded() {
        let parsed = parse(
            r#"{"reply":"New floor","floor":{"rows":[[0,1,null],[2,2],[4]],"door":[0,0],"door_direction":4}}"#,
            6,
            6,
            &allowed(),
        );
        assert_eq!(
            parsed.floor,
            Some(FloorProposal {
                rows: vec![vec![Some(0), Some(1), None], vec![Some(2), Some(2), None], vec![Some(4), None, None]],
                door: Some((0, 0)),
                door_direction: Some(4),
            })
        );
        for bad in [
            r#"{"reply":"x","floor":{"rows":[[0,33]]}}"#,
            r#"{"reply":"x","floor":{"rows":[[null,null]]}}"#,
            r#"{"reply":"x","floor":{"rows":[[0]],"door":[1,0]}}"#,
            r#"{"reply":"x","floor":{"rows":[[0]],"door_direction":8}}"#,
            r#"{"reply":"x","floor":{"rows":[[0]],"door_direction":-1}}"#,
        ] {
            assert!(parse(bad, 6, 6, &allowed()).floor.is_none(), "{bad}");
        }
    }

    #[test]
    fn a_preset_file_name_is_checked() {
        let ok = parse(r#"{"reply":"Saved","save":"my-room.json"}"#, 6, 6, &allowed());
        assert_eq!(ok.save.as_deref(), Some("my-room.json"));
        for bad in ["../room.json", "room.txt", ".hidden.json", "a/b.json", "room name.json", ""] {
            let text = format!(r#"{{"reply":"x","save":"{bad}"}}"#);
            assert!(parse(&text, 6, 6, &allowed()).save.is_none(), "{bad}");
        }
    }

    #[test]
    fn a_shop_lookup_and_a_room_value_request_are_read() {
        let shop = parse(r#"{"reply":"In the shop","shop":"rare_dragonlamp*1"}"#, 6, 6, &allowed());
        assert_eq!(shop.shop.as_deref(), Some("rare_dragonlamp*1"));
        let bad = parse(r#"{"reply":"x","shop":"../x"}"#, 6, 6, &allowed());
        assert!(bad.shop.is_none());
        let value = parse(r#"{"reply":"Checking","room_value":true}"#, 6, 6, &allowed());
        assert!(value.room_value);
        let plain = parse(r#"{"reply":"x"}"#, 6, 6, &allowed());
        assert!(!plain.room_value);
    }

    #[test]
    fn a_preset_is_written_as_g_presets() {
        let pieces = [
            Piece { key: None, code: "sofa_blue".to_owned(), x: 2, y: 3, z: 0.0, rotation: 4, state: 0 },
            Piece { key: None, code: "plant".to_owned(), x: 0, y: 0, z: 1.5, rotation: 2, state: 0 },
        ];
        assert_eq!(
            preset_json(&pieces, &Wired::default()),
            r#"{"furni":[{"id":1,"className":"sofa_blue","location":{"x":2,"y":3,"z":0},"rotation":4},{"id":2,"className":"plant","location":{"x":0,"y":0,"z":1.5},"rotation":2}],"wired":{}}"#
        );
    }
}
