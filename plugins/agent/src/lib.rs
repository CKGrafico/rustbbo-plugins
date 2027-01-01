mod chat;
mod plan;
mod catalog;
mod prompt;
mod room;
mod wired;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use plugins::prelude::*;
use serde::Deserialize;

use crate::plan::{FloorProposal, Piece, Suggestion};
use crate::prompt::{ApiError, ChatResponse, Message, request, user_content};
use crate::wired::Wired;

const ENDPOINT_GO: &str = "https://opencode.ai/inference/go/openai/v1/chat/completions";
const ENDPOINT_PAY: &str = "https://opencode.ai/inference/openai/v1/chat/completions";
const MODELS_GO: &str = "https://opencode.ai/inference/go/openai/v1/models";
const MODELS_PAY: &str = "https://opencode.ai/inference/openai/v1/models";
const KEY_FILE: &str = "key.json";
const TAG: &str = "chat";
const MODELS_TAG: &str = "models";
const MOST_TURNS: usize = 6;
const BLUEPRINT_TINT: Color = Color::of(0xA8E6FF);
const BLUEPRINT_OUTLINE: Color = Color::of(0x2F9BFF);
pub(crate) const USER_BG: Color = Color::of(0xe6f4f8);
pub(crate) const CARD_BG: Color = Color::of(0xffffff);
pub(crate) const CARD_BORDER: Color = Color::of(0xd5e6ec);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
enum Billing {
    #[default]
    #[label("OpenCode Go")]
    Go,
    #[label("Pay as you go")]
    PayAsYouGo,
}

impl Billing {
    fn endpoint(self) -> &'static str {
        match self {
            Self::Go => ENDPOINT_GO,
            Self::PayAsYouGo => ENDPOINT_PAY,
        }
    }

    fn models_endpoint(self) -> &'static str {
        match self {
            Self::Go => MODELS_GO,
            Self::PayAsYouGo => MODELS_PAY,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
enum BotShape {
    #[default]
    #[label("Circle")]
    Circle,
    #[label("Squircle")]
    Squircle,
    #[label("Pebble")]
    Pebble,
    #[label("Hexagon")]
    Hexagon,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
enum BotColor {
    #[default]
    #[label("Mint")]
    Mint,
    #[label("Sky")]
    Sky,
    #[label("Cobalt")]
    Cobalt,
    #[label("Lilac")]
    Lilac,
    #[label("Bubblegum")]
    Bubblegum,
    #[label("Cherry")]
    Cherry,
    #[label("Honey")]
    Honey,
    #[label("Lime")]
    Lime,
}

impl BotColor {
    fn palette(self) -> (Color, Color, Color, Color) {
        match self {
            Self::Mint => (Color::of(0xe0fff7), Color::of(0x6fe3bd), Color::of(0x2f9f84), Color::of(0x1c6b58)),
            Self::Sky => (Color::of(0xe6f6ff), Color::of(0x45b6ff), Color::of(0x2a6fd6), Color::of(0x14407a)),
            Self::Cobalt => (Color::of(0xe3eaff), Color::of(0x3b6cff), Color::of(0x2547c4), Color::of(0x111f6b)),
            Self::Lilac => (Color::of(0xf6f0ff), Color::of(0xb9a2ff), Color::of(0x7e63e0), Color::of(0x4b368f)),
            Self::Bubblegum => (Color::of(0xffeef8), Color::of(0xff7cc0), Color::of(0xd34b98), Color::of(0x85265c)),
            Self::Cherry => (Color::of(0xffe1e3), Color::of(0xf43f4b), Color::of(0xb5203a), Color::of(0x6e1124)),
            Self::Honey => (Color::of(0xfff8dc), Color::of(0xffc02e), Color::of(0xcc8d13), Color::of(0x755008)),
            Self::Lime => (Color::of(0xf2ffd6), Color::of(0xa5dc3a), Color::of(0x6fa21f), Color::of(0x3f5f10)),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct ModelInfo {
    id: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
struct ModelList {
    data: Vec<ModelInfo>,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct MarketCard {
    name: String,
    class: String,
    average: i32,
    lowest: i32,
    offers: i32,
    days: Vec<(i32, i32, i32)>,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct ValueItem {
    code: String,
    name: String,
    count: i32,
}

#[derive(Debug, Clone, Default, PartialEq)]
struct ValueReport {
    items: Vec<ValueItem>,
    prices: BTreeMap<String, (i32, i32, i32)>,
    done: bool,
    tick: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Turn {
    ask: String,
    reply: String,
}

#[plugin]
struct Agent {
    #[default("deepseek-v4.1-flash-fast")]
    model: String,
    billing: Billing,
    shape: BotShape,
    color: BotColor,
    #[default(true)]
    send_inventory: bool,
    #[default(true)]
    use_club: bool,
    #[default(true)]
    show_ghosts: bool,
    #[default(true)]
    hide_room: bool,
    prompt: String,
    #[skip]
    api_key: String,
    #[skip]
    session: String,
    #[skip]
    asking: bool,
    #[skip]
    answer: String,
    #[skip]
    pieces: Vec<Piece>,
    #[skip]
    wired: Wired,
    #[skip]
    suggestion: Option<Suggestion>,
    #[skip]
    command_copied: bool,
    #[skip]
    floor: Option<FloorProposal>,
    #[skip]
    floor_previewed: bool,
    #[skip]
    saved: String,
    #[skip]
    shop: Option<String>,
    #[skip]
    value_report: Option<ValueReport>,
    #[skip]
    value_tick: u32,
    #[skip]
    market: Option<MarketCard>,
    #[skip]
    dropped: usize,
    #[skip]
    missing: Vec<(String, i32)>,
    #[skip]
    door_blocked: bool,
    #[skip]
    door: Option<(i32, i32)>,
    #[skip]
    wired_dropped: usize,
    #[skip]
    error: String,
    #[skip]
    ghosts: bool,
    #[skip]
    copied: bool,
    #[skip]
    turns: Vec<Turn>,
    #[skip]
    history: Vec<Message>,
    #[skip]
    asked: String,
    #[skip]
    sent: String,
    #[skip]
    width: i32,
    #[skip]
    length: i32,
    #[skip]
    allowed: BTreeMap<String, i32>,
    #[skip]
    looked: bool,
    #[skip]
    waiting: Option<String>,
    #[skip]
    waiting_raw: String,
    #[skip]
    market_tick: u32,
    #[skip]
    retried: bool,
    #[skip]
    joy_until: Option<Duration>,
    #[skip]
    models: Vec<String>,
    #[skip]
    loading_models: bool,
    #[skip]
    models_error: String,
    #[skip]
    models_asked: bool,
}

impl Agent {
    fn show(&mut self) {
        Scenery.remove_ghosts();
        if self.hide_room {
            Things::Furni.hide();
        }
        for piece in &self.pieces {
            let direction = Direction::ALL.get(piece.rotation.rem_euclid(8) as usize).copied().unwrap_or(Direction::North);
            Ghost::new(&piece.code, (piece.x, piece.y))
                .direction(direction)
                .state(piece.state)
                .height(piece.z)
                .opacity(72)
                .tint(BLUEPRINT_TINT)
                .outline(BLUEPRINT_OUTLINE)
                .show();
        }
        self.ghosts = true;
    }

    fn hide(&mut self) {
        if self.ghosts {
            Scenery.remove_ghosts();
            Things::Furni.clean();
            self.ghosts = false;
        }
    }

    fn forget_plan(&mut self) {
        self.hide();
        self.answer.clear();
        self.pieces.clear();
        self.wired = Wired::default();
        self.suggestion = None;
        self.command_copied = false;
        self.floor = None;
        self.floor_previewed = false;
        self.saved.clear();
        self.shop = None;
        self.value_report = None;
        self.market = None;
        self.dropped = 0;
        self.missing.clear();
        self.door_blocked = false;
        self.door = None;
        self.wired_dropped = 0;
        self.error.clear();
        self.copied = false;
        self.asking = false;
        self.turns.clear();
        self.history.clear();
        self.asked.clear();
        self.sent.clear();
        self.width = 0;
        self.length = 0;
        self.allowed.clear();
        self.looked = false;
        self.retried = false;
        self.waiting = None;
        self.waiting_raw.clear();
        self.market_tick = self.market_tick.wrapping_add(1);
        self.joy_until = None;
        self.prompt.clear();
    }

    fn ask(&mut self) {
        let words = self.prompt.trim().to_owned();
        self.ask_words(&words);
    }

    fn propose_another(&mut self) {
        self.ask_words("Give me another idea for my last request: a different layout and style, same room and rules. Reply in the same language as my last request.");
    }

    fn ask_words(&mut self, words: &str) {
        if self.asking {
            return;
        }
        let words = words.trim();
        if words.is_empty() {
            self.error = "Write what you want first".to_owned();
            return;
        }
        let key = self.api_key.trim().to_owned();
        if key.is_empty() {
            self.error = "Add your OpenCode API key first".to_owned();
            return;
        }
        let Some(snapshot) = room::current(self.send_inventory, self.use_club) else {
            self.error = "You are not in a room".to_owned();
            return;
        };
        if snapshot.room.is_empty() && snapshot.stock.is_empty() && snapshot.lent.is_empty() {
            self.error = "There is nothing to design with".to_owned();
            return;
        }
        if self.session.is_empty() {
            self.session = format!("ses_agent_{}", Clock.seconds());
        }
        self.error.clear();
        self.copied = false;
        self.asking = true;
        self.looked = false;
        self.waiting = None;
        self.waiting_raw.clear();
        self.market_tick = self.market_tick.wrapping_add(1);
        self.market = None;
        self.suggestion = None;
        self.command_copied = false;
        self.saved.clear();
        self.shop = None;
        self.value_report = None;
        self.missing.clear();
        self.door_blocked = false;
        self.width = snapshot.width;
        self.length = snapshot.length;
        self.door = snapshot.door;
        self.allowed = snapshot.allowed.clone();
        let content = user_content(words, &snapshot);
        self.asked = words.to_owned();
        self.sent = content.clone();
        let body = request(&self.model, &self.history, content);
        Web.request(
            &Request::post(self.billing.endpoint())
                .header("Authorization", format!("Bearer {key}"))
                .header("x-opencode-session", self.session.clone())
                .json(&body)
                .tag(TAG),
        );
    }

    fn send_market_answer(&mut self, raw: String, data: String) {
        let mut follow = self.history.clone();
        follow.push(Message { role: "user".to_owned(), content: self.sent.clone() });
        follow.push(Message { role: "assistant".to_owned(), content: raw });
        let key = self.api_key.trim().to_owned();
        let body = request(&self.model, &follow, data);
        Web.request(
            &Request::post(self.billing.endpoint())
                .header("Authorization", format!("Bearer {key}"))
                .header("x-opencode-session", self.session.clone())
                .json(&body)
                .tag(TAG),
        );
    }

    fn finish(&mut self, reply: &WebReply) {
        self.asking = false;
        self.copied = false;
        if !reply.is_fine() {
            let from_page = reply.json::<ApiError>().map(|error| error.error.message).unwrap_or_default();
            let reason = if from_page.trim().is_empty() {
                reply.failure.clone().unwrap_or_else(|| format!("The page answered {}", reply.status))
            } else {
                from_page
            };
            if !self.retried && reply.failure.as_deref().is_some_and(|why| why.contains("timeout")) {
                self.retried = true;
                self.asking = true;
                let content = self.sent.clone();
                let body = request(&self.model, &self.history, content);
                let key = self.api_key.trim().to_owned();
                Web.request(
                    &Request::post(self.billing.endpoint())
                        .header("Authorization", format!("Bearer {key}"))
                        .header("x-opencode-session", self.session.clone())
                        .json(&body)
                        .tag(TAG),
                );
                return;
            }
            self.error = reason;
            self.joy_until = None;
            self.asked.clear();
            self.sent.clear();
            self.waiting = None;
            self.waiting_raw.clear();
            return;
        }
        let Some(content) = reply.json::<ChatResponse>().and_then(|chat| chat.content()) else {
            self.error = "The answer was not understood".to_owned();
            self.asked.clear();
            self.sent.clear();
            self.waiting = None;
            self.waiting_raw.clear();
            return;
        };
        if self.width <= 0 || self.length <= 0 {
            self.error = "You are not in a room".to_owned();
            return;
        }
        if !self.looked
            && let Some(item) = plan::lookup_of(&content)
        {
            self.looked = true;
            self.asking = true;
            self.waiting = Some(item.clone());
            self.waiting_raw = content;
            self.market_tick = self.market_tick.wrapping_add(1);
            let tick = self.market_tick;
            Market.ask_prices(item);
            Clock.after(Duration::from_secs(20), move |plugin: &mut Self| {
                if plugin.waiting.is_some() && plugin.market_tick == tick {
                    plugin.waiting = None;
                    plugin.waiting_raw.clear();
                    plugin.asking = false;
                    plugin.error = "The marketplace did not answer".to_owned();
                }
            });
            return;
        }
        let allowed = std::mem::take(&mut self.allowed);
        let parsed = plan::parse(&content, self.width, self.length, &allowed);
        if parsed.reply.is_empty()
            && parsed.pieces.as_ref().is_none_or(|pieces| pieces.is_empty())
            && parsed.wired.as_ref().is_none_or(|wired| wired.is_empty())
            && parsed.command.is_none()
            && parsed.floor.is_none()
            && parsed.shop.is_none()
            && !parsed.room_value
        {
            self.error = "The answer was empty".to_owned();
            self.asked.clear();
            self.sent.clear();
            self.waiting = None;
            self.waiting_raw.clear();
            return;
        }
        let missing = parsed.missing.clone();
        let door_blocked = parsed
            .pieces
            .as_ref()
            .is_some_and(|pieces| self.door.is_some_and(|(x, y)| pieces.iter().any(|piece| piece.x == x && piece.y == y)));
        self.answer = parsed.reply.clone();
        self.suggestion = parsed.command;
        self.command_copied = false;
        self.shop = parsed.shop.clone();
        if let Some(floor) = parsed.floor {
            self.floor = Some(floor);
            self.floor_previewed = false;
        }
        if let Some(pieces) = parsed.pieces {
            self.pieces = pieces;
            self.dropped = parsed.dropped;
            self.missing = missing;
            self.door_blocked = door_blocked;
            self.wired_dropped = parsed.wired_dropped;
            self.wired = match parsed.wired {
                Some(wired) => wired,
                None => self.wired.prune(&self.pieces),
            };
            if self.show_ghosts && !self.pieces.is_empty() {
                self.show();
            } else {
                self.hide();
            }
        }
        if parsed.room_value {
            self.start_room_value();
        }
        if let Some(name) = parsed.save.clone()
            && !self.pieces.is_empty()
        {
            let json = plan::preset_json(&self.pieces, &self.wired);
            if Storage.write_bytes(&name, json.as_bytes()) {
                self.saved = name;
            } else {
                self.error = "There is no room to save the file".to_owned();
            }
        }
        self.waiting = None;
        self.waiting_raw.clear();
        self.turns.push(Turn { ask: std::mem::take(&mut self.asked), reply: parsed.reply });
        while self.turns.len() > MOST_TURNS {
            self.turns.remove(0);
        }
        self.history.push(Message { role: "user".to_owned(), content: std::mem::take(&mut self.sent) });
        self.history.push(Message { role: "assistant".to_owned(), content });
        while self.history.len() > MOST_TURNS * 2 {
            self.history.remove(0);
        }
        self.prompt.clear();
        self.joy_until = Some(Clock.open_for() + Duration::from_millis(1800));
    }

    fn load_models(&mut self) {
        let key = self.api_key.trim().to_owned();
        if key.is_empty() || self.loading_models {
            return;
        }
        self.loading_models = true;
        self.models_error.clear();
        Web.request(
            &Request::get(self.billing.models_endpoint())
                .header("Authorization", format!("Bearer {key}"))
                .tag(MODELS_TAG),
        );
    }

    fn finish_models(&mut self, reply: &WebReply) {
        self.loading_models = false;
        if !reply.is_fine() {
            let from_page = reply.json::<ApiError>().map(|error| error.error.message).unwrap_or_default();
            self.models_error = if from_page.trim().is_empty() {
                reply.failure.clone().unwrap_or_else(|| format!("The page answered {}", reply.status))
            } else {
                from_page
            };
            return;
        }
        let Some(list) = reply.json::<ModelList>() else {
            self.models_error = "The answer was not understood".to_owned();
            return;
        };
        let mut ids: Vec<String> = list.data.into_iter().map(|item| item.id.trim().to_owned()).filter(|id| !id.is_empty()).collect();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            self.models_error = "The answer was empty".to_owned();
            return;
        }
        self.models = ids;
        if self.model.trim().is_empty() {
            if let Some(first) = self.models.first() {
                self.model = first.clone();
            }
        }
    }

    fn model_options(&self) -> Vec<String> {
        let mut list = self.models.clone();
        let current = self.model.trim().to_owned();
        if !current.is_empty() && !list.contains(&current) {
            list.insert(0, current);
        }
        list
    }

    fn start_room_value(&mut self) {
        let mut counts: BTreeMap<String, (String, i32)> = BTreeMap::new();
        for furni in Furniture.all() {
            if furni.class.on_wall || furni.class.code.starts_with("wf_") {
                continue;
            }
            let entry = counts.entry(furni.class.code.clone()).or_insert_with(|| (furni.class.name.clone(), 0));
            entry.1 += 1;
        }
        let mut items: Vec<ValueItem> = counts
            .into_iter()
            .map(|(code, (name, count))| ValueItem { code, name, count })
            .collect();
        items.sort_by(|left, right| right.count.cmp(&left.count).then_with(|| left.name.cmp(&right.name)));
        items.truncate(10);
        if items.is_empty() {
            return;
        }
        self.value_tick = self.value_tick.wrapping_add(1);
        let tick = self.value_tick;
        let codes: Vec<String> = items.iter().map(|item| item.code.clone()).collect();
        self.value_report = Some(ValueReport { items, prices: BTreeMap::new(), done: false, tick });
        for code in &codes {
            Market.ask_prices(code.as_str());
        }
        Clock.after(Duration::from_secs(20), move |plugin: &mut Self| {
            if let Some(report) = plugin.value_report.as_mut()
                && report.tick == tick
                && !report.done
            {
                report.done = true;
            }
        });
    }

    fn copy(&mut self) {
        if self.pieces.is_empty() {
            return;
        }
        Clipboard.write(plan::preset_json(&self.pieces, &self.wired));
        self.copied = true;
    }

    fn suggest(&mut self, words: &str) {
        if self.asking {
            return;
        }
        self.prompt = Hotel.translate(words);
        self.ask();
    }

    fn draw_shape(&self, draw: &mut Sketch, color: Color, grow: i32, bob: i32) {
        match self.shape {
            BotShape::Circle => {
                draw.circle((24, 23 + bob), (16 + grow) as u32).color(color);
            }
            BotShape::Squircle => {
                let x = 8 - grow;
                let y = 7 - grow;
                let size = (32 + grow * 2) as u32;
                let radius = (9 + grow) as u32;
                let r = radius as i32;
                let s = size as i32;
                draw.rect((x + r, y), (size - radius * 2, size)).color(color);
                draw.rect((x, y + r), (size, size - radius * 2)).color(color);
                for (cx, cy) in [(x + r, y + r), (x + s - r, y + r), (x + r, y + s - r), (x + s - r, y + s - r)] {
                    draw.circle((cx, cy + bob), radius).color(color);
                }
            }
            BotShape::Pebble => {
                for (cx, cy, radius) in [(18, 26 + bob, 12), (29, 25 + bob, 13), (26, 19 + bob, 11)] {
                    draw.circle((cx, cy), (radius + grow) as u32).color(color);
                }
            }
            BotShape::Hexagon => {
                let radius = (17 + grow) as f32;
                let mut corners = [(0, 0); 6];
                for (at, corner) in corners.iter_mut().enumerate() {
                    let angle = at as f32 * std::f32::consts::TAU / 6.0;
                    *corner = ((24.0 + angle.cos() * radius).round() as i32, (23 + bob + (angle.sin() * radius).round() as i32));
                }
                draw.polygon(corners).color(color);
            }
        }
    }

    fn draw_agent(&self, draw: &mut Sketch) {
        let now = Clock.open_for();
        let tick = now.as_millis() as i64;
        let joy = self.joy_until.is_some_and(|until| now < until);
        let worried = !self.error.is_empty();
        let mode = if self.asking { ((tick / 1500) % 4) as i32 } else { -1 };
        let bob = if self.asking {
            ((tick / 170) % 2) as i32
        } else if joy {
            if ((tick / 140) % 3) == 1 { -3 } else { 0 }
        } else {
            ((tick / 420) % 2) as i32
        };
        let blink = !self.asking && !joy && ((tick / 2100) % 6 == 0);
        let look = if self.asking && mode == 3 {
            match ((tick / 260) % 3) as i32 {
                0 => -2,
                1 => 0,
                _ => 2,
            }
        } else if worried {
            0
        } else {
            match ((tick / 1200) % 4) as i32 {
                0 => -1,
                2 => 1,
                _ => 0,
            }
        };
        let (lit, base, deep, dark) = self.color.palette();
        let white = Color::WHITE;
        let glow = Color::of(0xf7c948);
        let pale = Color::of(0xffe98a);
        draw.rect((12, 42), (24, 2)).color(dark).opacity(18);
        if self.asking && mode == 2 {
            let pulse = ((tick / 240) % 3) as u32;
            draw.circle((24, 23 + bob), 17 + pulse).color(lit).opacity(20);
        }
        self.draw_shape(draw, dark, 1, bob);
        self.draw_shape(draw, base, 0, bob);
        let (hx, hy, hr, sx, sy) = match self.shape {
            BotShape::Circle => (20, 18 + bob, 9, 17, 14 + bob),
            BotShape::Squircle => (19, 17 + bob, 8, 16, 13 + bob),
            BotShape::Pebble => (19, 19 + bob, 7, 16, 16 + bob),
            BotShape::Hexagon => (19, 18 + bob, 7, 16, 15 + bob),
        };
        draw.circle((hx, hy), hr).color(lit).opacity(55);
        draw.circle((sx, sy), 3).color(white).opacity(65);
        let (dx, dy, dr) = match self.shape {
            BotShape::Circle => (28, 29 + bob, 7),
            BotShape::Squircle => (28, 29 + bob, 6),
            BotShape::Pebble => (29, 28 + bob, 6),
            BotShape::Hexagon => (27, 29 + bob, 5),
        };
        draw.circle((dx, dy), dr).color(deep).opacity(38);
        let eye = if self.asking { 18 + bob } else { 20 + bob };
        if joy {
            for x0 in [18 + look, 27 + look] {
                draw.rect((x0, eye + 3), (1, 2)).color(dark);
                draw.rect((x0 + 1, eye + 1), (3, 2)).color(dark);
                draw.rect((x0 + 4, eye + 3), (1, 2)).color(dark);
            }
        } else if blink || worried {
            draw.rect((19 + look, eye + 4), (5, 2)).color(dark);
            draw.rect((27 + look, eye + 4), (5, 2)).color(dark);
        } else {
            for x0 in [18 + look, 26 + look] {
                draw.rect((x0 + 1, eye), (3, 1)).color(dark);
                draw.rect((x0, eye + 1), (5, 6)).color(dark);
                draw.rect((x0 + 1, eye + 7), (3, 1)).color(dark);
                draw.rect((x0 + 1, eye + 2), (2, 2)).color(white);
            }
        }
        if self.asking {
            match mode {
                0 => {
                    for dot in 0..3 {
                        let phase = ((tick / 150) as i32 + dot) % 3;
                        let lift = if phase == 0 { 2 } else { 0 };
                        draw.circle((20 + dot * 4, 42 + bob - lift), 1).color(pale);
                    }
                }
                1 => {
                    let angle = (tick as f32 / 140.0) % std::f32::consts::TAU;
                    for dot in 0..6 {
                        let a = angle + dot as f32 * std::f32::consts::TAU / 6.0;
                        let px = (24.0 + a.cos() * 19.0).round() as i32;
                        let py = (23.0 + bob as f32 + a.sin() * 19.0).round() as i32;
                        draw.circle((px, py), if dot % 2 == 0 { 2 } else { 1 }).color(glow).opacity(if dot % 2 == 0 { 90 } else { 55 });
                    }
                }
                2 => {
                    let angle = (tick as f32 / -160.0) % std::f32::consts::TAU;
                    for dot in 0..4 {
                        let a = angle + dot as f32 * std::f32::consts::TAU / 4.0;
                        let px = (24.0 + a.cos() * 20.0).round() as i32;
                        let py = (23.0 + bob as f32 + a.sin() * 20.0).round() as i32;
                        draw.circle((px, py), 1).color(pale);
                    }
                }
                _ => {
                    let angle = (tick as f32 / 110.0) % std::f32::consts::TAU;
                    for dot in 0..3 {
                        let a = angle + dot as f32 * std::f32::consts::TAU / 3.0;
                        let px = (24.0 + a.cos() * 20.0).round() as i32;
                        let py = (23.0 + bob as f32 + a.sin() * 14.0).round() as i32;
                        draw.circle((px, py), 1).color(glow);
                    }
                }
            }
        } else if worried {
            if ((tick / 320) % 2) == 0 {
                draw.circle((40, 7), 3).color(Color::RED);
            }
        }
    }
}

#[events]
impl Events for Agent {
    fn started(&mut self, _: &Started) {
        let saved: Option<String> = Storage.load(KEY_FILE);
        if let Some(saved) = saved {
            self.api_key = saved;
        }
        if self.session.is_empty() {
            self.session = format!("ses_agent_{}", Clock.seconds());
        }
    }

    fn room_entered(&mut self) {
        self.forget_plan();
    }

    fn web_reply(&mut self, reply: &WebReply) {
        if reply.tag == MODELS_TAG {
            self.finish_models(reply);
            return;
        }
        if reply.tag != TAG {
            return;
        }
        self.finish(reply);
    }

    fn market_prices(&mut self, prices: &MarketPrices) {
        if let Some(report) = self.value_report.as_mut()
            && !report.done
            && report.items.iter().any(|item| item.code == prices.class)
        {
            report.prices.insert(prices.class.clone(), (prices.average, prices.lowest, prices.offers));
            let all = report.items.iter().all(|item| report.prices.contains_key(&item.code));
            if all {
                report.done = true;
            }
            return;
        }
        let Some(item) = self.waiting.take() else {
            return;
        };
        self.market_tick = self.market_tick.wrapping_add(1);
        let raw = std::mem::take(&mut self.waiting_raw);
        self.market = Some(MarketCard {
            name: prices.name.clone(),
            class: prices.class.clone(),
            average: prices.average,
            lowest: prices.lowest,
            offers: prices.offers,
            days: prices.days.iter().take(7).map(|day| (day.ago, day.average, day.sold)).collect(),
        });
        let mut data = format!(
            "Marketplace data from the hotel for {} ({}): average price {} credits, lowest offer now {} credits, {} offers for sale now.",
            prices.name, prices.class, prices.average, prices.lowest, prices.offers
        );
        if !prices.days.is_empty() {
            data.push_str("\nRecent days (days ago: average credits, sold):\n");
            for day in prices.days.iter().take(7) {
                data.push_str(&format!("- {} days ago: {} credits, {} sold\n", day.ago, day.average, day.sold));
            }
        }
        data.push_str(&format!(
            "\n\nThe player looked for: {item}. Using this market data, answer the player's last message. Answer ONLY with the JSON object described before. Include \"furni\" only if the layout changes."
        ));
        self.send_market_answer(raw, data);
    }
}

#[actions]
impl Agent {
    /// Plans a room with AI and copies it as a preset for Ezbuilder or Presets.
    #[window("Agent", width = 440, height = 560, resizable = true)]
    #[command("agent")]
    #[toolbar("icon.png", "Open Agent")]
    fn panel(&mut self, ui: &mut Ui) {
        self.draw_panel(ui);
    }

    /// Asks Agent a question or a room design and opens the chat.
    #[command("agent-ask")]
    fn ask_command(&mut self, words: String) {
        self.prompt = words;
        self.ask();
        Self::PANEL.open();
    }
}
