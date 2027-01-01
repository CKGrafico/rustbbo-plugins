use serde::{Deserialize, Serialize};

use crate::room::Snapshot;

const GUIDE: &str = include_str!("guide.md");
const DESIGN: &str = include_str!("design.md");
const FURNI: &str = include_str!("furni.md");
const HISTORY: &str = include_str!("history.md");
const MARKET: &str = include_str!("market.md");
const WIRED: &str = include_str!("wired.md");
const PLUGINS: &str = include_str!("plugins.md");

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub reasoning_effort: String,
    pub messages: Vec<Message>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ChatMessage {
    pub role: String,
    pub content: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ChatChoice {
    pub message: ChatMessage,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ChatResponse {
    pub choices: Vec<ChatChoice>,
}

impl ChatResponse {
    pub fn content(&self) -> Option<String> {
        let content = self.choices.first()?.message.content.as_deref()?.trim();
        (!content.is_empty()).then(|| content.to_owned())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ApiErrorBody {
    pub message: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct ApiError {
    pub error: ApiErrorBody,
}

pub fn user_content(words: &str, snapshot: &Snapshot) -> String {
    let mut text = String::new();
    text.push_str(&format!(
        "Room size: {} x {} tiles (x from 0 to {}, y from 0 to {}).\n",
        snapshot.width,
        snapshot.length,
        snapshot.width - 1,
        snapshot.length - 1
    ));
    if let Some((x, y)) = snapshot.door {
        text.push_str(&format!("Door tile: ({x}, {y}). Keep it free.\n"));
    }
    if let Some((code, name, x, y)) = &snapshot.pointed {
        text.push_str(&format!(
            "Furniture under the pointer: {code} | {name} at ({x}, {y}). Use it when the player says \"this\" or \"the one I point at\".\n"
        ));
    }
    if !snapshot.floor.is_empty() {
        let rows = serde_json::to_string(&snapshot.floor).unwrap_or_default();
        text.push_str(&format!(
            "Current floor plan (rows from y=0 back to front, each row is x=0 to width-1; values are heights 0-32 or null where there is no floor):\n{rows}\n"
        ));
    }
    text.push_str(&format!("\nRequest:\n{words}\n\n"));
    text.push_str("Furniture in the room (can be moved):\n");
    if snapshot.room.is_empty() {
        text.push_str("- none\n");
    }
    for piece in &snapshot.room {
        text.push_str(&format!(
            "- {} | {} | at ({}, {}) | z {:.2} | rotation {} | size {}x{}\n",
            piece.code, piece.name, piece.x, piece.y, piece.height, piece.rotation, piece.width, piece.length
        ));
    }
    if !snapshot.stock.is_empty() {
        text.push_str("\nInventory (owned):\n");
        for item in &snapshot.stock {
            text.push_str(&format!(
                "- {} | {} | count {} | size {}x{}\n",
                item.code, item.name, item.count, item.width, item.length
            ));
        }
    } else {
        text.push_str("\nInventory: not shared. Use only the furniture listed in the room.\n");
    }
    if !snapshot.lent.is_empty() {
        text.push_str("\nBuilders Club (can be borrowed here, no limit):\n");
        for item in &snapshot.lent {
            text.push_str(&format!(
                "- {} | {} | size {}x{}\n",
                item.code, item.name, item.width, item.length
            ));
        }
    }
    if !snapshot.wired.is_empty() {
        text.push_str("\nWired boxes available (code | name | up to how many you can place):\n");
        for item in &snapshot.wired {
            text.push_str(&format!("- {} | {} | up to {}\n", item.code, item.name, item.count));
        }
    }
    if snapshot.left_out > 0 {
        text.push_str(&format!("\n{} more kinds or pieces were left out of this list.\n", snapshot.left_out));
    }
    text
}

pub fn request(model: &str, history: &[Message], content: String) -> ChatRequest {
    let mut messages = Vec::with_capacity(history.len() + 2);
    messages.push(Message {
        role: "system".to_owned(),
        content: format!("{GUIDE}\n\n{DESIGN}\n\n{FURNI}\n\n{HISTORY}\n\n{MARKET}\n\n{WIRED}\n\n{PLUGINS}"),
    });
    messages.extend(history.iter().cloned());
    messages.push(Message { role: "user".to_owned(), content });
    ChatRequest { model: model.trim().to_owned(), reasoning_effort: "low".to_owned(), messages }
}
