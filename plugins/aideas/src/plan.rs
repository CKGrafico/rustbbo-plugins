use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

const MOST: usize = 120;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Piece {
    pub code: String,
    pub x: i32,
    pub y: i32,
    pub z: f32,
    pub rotation: i32,
    pub state: i32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct Answer {
    reply: String,
    furni: Option<Vec<Piece>>,
    lookup: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parsed {
    pub reply: String,
    pub pieces: Option<Vec<Piece>>,
    pub dropped: usize,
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

pub fn parse(text: &str, width: i32, length: i32, allowed: &BTreeMap<String, i32>) -> Parsed {
    let Some(answer) = json_part(text).and_then(|part| serde_json::from_str::<Answer>(part).ok()) else {
        return Parsed { reply: text.trim().to_owned(), pieces: None, dropped: 0 };
    };
    let Some(given) = answer.furni else {
        return Parsed { reply: answer.reply.trim().to_owned(), pieces: None, dropped: 0 };
    };
    let mut used: BTreeMap<String, i32> = BTreeMap::new();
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
            continue;
        };
        let already = used.get(&code).copied().unwrap_or(0);
        if !fits || already >= limit {
            dropped += 1;
            continue;
        }
        used.insert(code.clone(), already + 1);
        pieces.push(Piece { code, x: piece.x, y: piece.y, z, rotation, state: piece.state.max(0) });
    }
    Parsed { reply: answer.reply.trim().to_owned(), pieces: Some(pieces), dropped }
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

pub fn preset_json(pieces: &[Piece]) -> String {
    let items: Vec<String> = pieces
        .iter()
        .enumerate()
        .map(|(at, piece)| {
            format!(
                r#"{{"id":{},"className":"{}","location":{{"x":{},"y":{},"z":{}}},"rotation":{}}}"#,
                at + 1,
                escaped(&piece.code),
                piece.x,
                piece.y,
                number(piece.z),
                piece.rotation
            )
        })
        .collect();
    format!(r#"{{"furni":[{}],"wired":{{}}}}"#, items.join(","))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowed() -> BTreeMap<String, i32> {
        BTreeMap::from([("sofa_blue".to_owned(), 2), ("plant".to_owned(), 1)])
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
        assert_eq!(pieces[0], Piece { code: "sofa_blue".to_owned(), x: 1, y: 2, z: 0.0, rotation: 4, state: 0 });
        assert_eq!(pieces[1].z, 2.0);
        assert_eq!(parsed.dropped, 3);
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
    fn a_preset_is_written_as_g_presets() {
        let pieces = [
            Piece { code: "sofa_blue".to_owned(), x: 2, y: 3, z: 0.0, rotation: 4, state: 0 },
            Piece { code: "plant".to_owned(), x: 0, y: 0, z: 1.5, rotation: 2, state: 0 },
        ];
        assert_eq!(
            preset_json(&pieces),
            r#"{"furni":[{"id":1,"className":"sofa_blue","location":{"x":2,"y":3,"z":0},"rotation":4},{"id":2,"className":"plant","location":{"x":0,"y":0,"z":1.5},"rotation":2}],"wired":{}}"#
        );
    }
}
