use serde::{Deserialize, Serialize};

use crate::furni_db;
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
    let codes = snapshot
        .room
        .iter()
        .map(|piece| piece.code.as_str())
        .chain(snapshot.stock.iter().map(|item| item.code.as_str()))
        .chain(snapshot.lent.iter().map(|item| item.code.as_str()))
        .chain(snapshot.wired.iter().map(|item| item.code.as_str()))
        .chain(snapshot.pointed.iter().map(|(code, _, _, _)| code.as_str()));
    let notes = furni_db::notes(codes);
    let note = |code: &str| notes.get(code).map(|note| format!(" | {note}")).unwrap_or_default();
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
        if let Some(entry) = furni_db::find(code) {
            text.push_str(&format!("Details of the piece under the pointer: {}\n", entry.detail()));
        }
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
            "- {} | {} | at ({}, {}) | z {:.2} | rotation {} | size {}x{}{}\n",
            piece.code, piece.name, piece.x, piece.y, piece.height, piece.rotation, piece.width, piece.length, note(&piece.code)
        ));
    }
    if !snapshot.stock.is_empty() {
        text.push_str("\nInventory (owned):\n");
        for item in &snapshot.stock {
            text.push_str(&format!(
                "- {} | {} | count {} | size {}x{}{}\n",
                item.code, item.name, item.count, item.width, item.length, note(&item.code)
            ));
        }
    } else {
        text.push_str("\nInventory: not shared. Use only the furniture listed in the room.\n");
    }
    if !snapshot.lent.is_empty() {
        text.push_str("\nBuilders Club (can be borrowed here, no limit):\n");
        for item in &snapshot.lent {
            text.push_str(&format!(
                "- {} | {} | size {}x{}{}\n",
                item.code, item.name, item.width, item.length, note(&item.code)
            ));
        }
    }
    if !snapshot.wired.is_empty() {
        text.push_str("\nWired boxes available (code | name | up to how many you can place):\n");
        for item in &snapshot.wired {
            text.push_str(&format!("- {} | {} | up to {}{}\n", item.code, item.name, item.count, note(&item.code)));
        }
    }
    if snapshot.left_out > 0 {
        text.push_str(&format!("\n{} more kinds or pieces were left out of this list.\n", snapshot.left_out));
    }
    text.push_str("\nPlugins available now (discovered in the client; other installed plugins may add more later):\n");
    if snapshot.plugins.is_empty() {
        text.push_str("- none\n");
    } else {
        for plugin in &snapshot.plugins {
            let category = if plugin.category.is_empty() { "no category" } else { plugin.category.as_str() };
            text.push_str(&format!("- {} | {} | {} | {}\n", plugin.id, plugin.name, category, plugin.description));
            for command in &plugin.commands {
                text.push_str(&format!("  command :{} | {} | {}\n", command.name, command.help, command.usage));
            }
            if !plugin.windows.is_empty() {
                text.push_str(&format!("  windows: {}\n", plugin.windows.join(", ")));
            }
        }
    }
    text
}

fn system_text() -> String {
    format!("{GUIDE}\n\n{DESIGN}\n\n{FURNI}\n\n{HISTORY}\n\n{MARKET}\n\n{WIRED}\n\n{PLUGINS}")
}

pub fn messages(history: &[Message], content: String) -> Vec<Message> {
    let mut messages = Vec::with_capacity(history.len() + 2);
    messages.push(Message { role: "system".to_owned(), content: system_text() });
    messages.extend(history.iter().cloned());
    messages.push(Message { role: "user".to_owned(), content });
    messages
}

pub fn follow_up(history: &[Message], sent: &str, raw: &str, data: String) -> Vec<Message> {
    let mut messages = Vec::with_capacity(history.len() + 4);
    messages.push(Message { role: "system".to_owned(), content: system_text() });
    messages.extend(history.iter().cloned());
    messages.push(Message { role: "user".to_owned(), content: sent.to_owned() });
    messages.push(Message { role: "assistant".to_owned(), content: raw.to_owned() });
    messages.push(Message { role: "user".to_owned(), content: data });
    messages
}

pub fn openai_body(model: &str, messages: &[Message]) -> serde_json::Value {
    serde_json::json!({"model": model.trim(), "messages": messages})
}

pub fn anthropic_body(model: &str, messages: &[Message]) -> serde_json::Value {
    let system: Vec<&str> = messages.iter().filter(|message| message.role == "system").map(|message| message.content.as_str()).collect();
    let conversation: Vec<serde_json::Value> = messages
        .iter()
        .filter(|message| message.role != "system")
        .map(|message| serde_json::json!({"role": message.role, "content": message.content}))
        .collect();
    serde_json::json!({
        "model": model.trim(),
        "max_tokens": 4096,
        "system": system.join("\n\n"),
        "messages": conversation,
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct AnthropicPart {
    text: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct AnthropicResponse {
    content: Vec<AnthropicPart>,
}

pub fn response_content(text: &str) -> Option<String> {
    if let Ok(chat) = serde_json::from_str::<ChatResponse>(text)
        && let Some(content) = chat.content()
    {
        return Some(content);
    }
    let body = serde_json::from_str::<AnthropicResponse>(text).ok()?;
    let joined: String = body.content.into_iter().filter_map(|part| part.text).collect();
    let trimmed = joined.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
