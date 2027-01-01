use serde::{Deserialize, Serialize};

use crate::room::Snapshot;

const GUIDE: &str = include_str!("guide.md");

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
    text.push_str(&format!("\nRequest:\n{words}\n\n"));
    text.push_str("Furniture in the room (can be moved):\n");
    if snapshot.room.is_empty() {
        text.push_str("- none\n");
    }
    for piece in &snapshot.room {
        text.push_str(&format!(
            "- {} | {} | at ({}, {}) | z {:.2} | rotation {}\n",
            piece.code, piece.name, piece.x, piece.y, piece.height, piece.rotation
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
    if snapshot.left_out > 0 {
        text.push_str(&format!("\n{} more kinds or pieces were left out of this list.\n", snapshot.left_out));
    }
    text
}

pub fn request(model: &str, history: &[Message], content: String) -> ChatRequest {
    let mut messages = Vec::with_capacity(history.len() + 2);
    messages.push(Message { role: "system".to_owned(), content: GUIDE.to_owned() });
    messages.extend(history.iter().cloned());
    messages.push(Message { role: "user".to_owned(), content });
    ChatRequest { model: model.trim().to_owned(), reasoning_effort: "low".to_owned(), messages }
}
