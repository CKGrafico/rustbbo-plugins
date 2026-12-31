mod plan;
mod prompt;
mod room;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use plugins::prelude::*;

use crate::plan::Piece;
use crate::prompt::{ApiError, ChatResponse, Message, request, user_content};

const ENDPOINT_GO: &str = "https://opencode.ai/inference/go/openai/v1/chat/completions";
const ENDPOINT_PAY: &str = "https://opencode.ai/inference/openai/v1/chat/completions";
const KEY_FILE: &str = "key.json";
const TAG: &str = "chat";
const MOST_TURNS: usize = 6;
const BLUEPRINT_TINT: Color = Color::of(0x8FD8FF);
const BLUEPRINT_OUTLINE: Color = Color::of(0x2F8FDF);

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
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
enum BotColor {
    #[default]
    #[label("Turquoise")]
    Teal,
    #[label("Coral")]
    Coral,
    #[label("Amber")]
    Amber,
    #[label("Pink")]
    Pink,
    #[label("Violet")]
    Violet,
    #[label("Lime")]
    Lime,
    #[label("Aqua")]
    Aqua,
    #[label("Slate")]
    Slate,
}

impl BotColor {
    fn palette(self) -> (Color, Color, Color, Color) {
        match self {
            Self::Teal => (Color::of(0x0f7794), Color::of(0x3fb0cf), Color::of(0xa6ecf7), Color::of(0x05303d)),
            Self::Coral => (Color::of(0xd9534f), Color::of(0xf28379), Color::of(0xffd0c7), Color::of(0x4a1410)),
            Self::Amber => (Color::of(0xe08a1e), Color::of(0xf7b955), Color::of(0xffe7a8), Color::of(0x4a2b00)),
            Self::Pink => (Color::of(0xd957b0), Color::of(0xf28bd6), Color::of(0xffd1f0), Color::of(0x4a1240)),
            Self::Violet => (Color::of(0x7c5cff), Color::of(0xaa95ff), Color::of(0xe0d8ff), Color::of(0x241757)),
            Self::Lime => (Color::of(0x6aa32c), Color::of(0x9bd45c), Color::of(0xdcf5b0), Color::of(0x1f3b08)),
            Self::Aqua => (Color::of(0x199e8f), Color::of(0x4fd0bd), Color::of(0xc4fff3), Color::of(0x063934)),
            Self::Slate => (Color::of(0x5b6b82), Color::of(0x8ea2bd), Color::of(0xd9e4f2), Color::of(0x1a2230)),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Turn {
    ask: String,
    reply: String,
}

#[plugin]
struct Aideas {
    #[default("deepseek-v4.1-flash-fast")]
    model: String,
    billing: Billing,
    color: BotColor,
    #[default(true)]
    send_inventory: bool,
    #[default(true)]
    show_ghosts: bool,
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
    dropped: usize,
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
}

impl Aideas {
    fn show(&mut self) {
        Scenery.remove_ghosts();
        for piece in &self.pieces {
            let direction = Direction::ALL.get(piece.rotation.rem_euclid(8) as usize).copied().unwrap_or(Direction::North);
            Ghost::new(&piece.code, (piece.x, piece.y))
                .direction(direction)
                .state(piece.state)
                .height(piece.z)
                .opacity(55)
                .tint(BLUEPRINT_TINT)
                .outline(BLUEPRINT_OUTLINE)
                .show();
        }
        self.ghosts = true;
    }

    fn hide(&mut self) {
        if self.ghosts {
            Scenery.remove_ghosts();
            self.ghosts = false;
        }
    }

    fn forget_plan(&mut self) {
        self.hide();
        self.answer.clear();
        self.pieces.clear();
        self.dropped = 0;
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
        self.prompt.clear();
    }

    fn ask(&mut self) {
        if self.asking {
            return;
        }
        let words = self.prompt.trim().to_owned();
        if words.is_empty() {
            self.error = "Write what you want first".to_owned();
            return;
        }
        let key = self.api_key.trim().to_owned();
        if key.is_empty() {
            self.error = "Add your OpenCode API key first".to_owned();
            return;
        }
        let Some(snapshot) = room::current(self.send_inventory) else {
            self.error = "You are not in a room".to_owned();
            return;
        };
        if snapshot.room.is_empty() && snapshot.stock.is_empty() {
            self.error = "There is nothing to design with".to_owned();
            return;
        }
        if self.session.is_empty() {
            self.session = format!("ses_aideas_{}", Clock.seconds());
        }
        self.error.clear();
        self.copied = false;
        self.asking = true;
        self.looked = false;
        self.waiting = None;
        self.waiting_raw.clear();
        self.market_tick = self.market_tick.wrapping_add(1);
        self.width = snapshot.width;
        self.length = snapshot.length;
        self.allowed = snapshot.allowed.clone();
        let content = user_content(&words, &snapshot);
        self.asked = words;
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
        if parsed.reply.is_empty() && parsed.pieces.as_ref().is_none_or(|pieces| pieces.is_empty()) {
            self.error = "The answer was empty".to_owned();
            self.asked.clear();
            self.sent.clear();
            self.waiting = None;
            self.waiting_raw.clear();
            return;
        }
        self.answer = parsed.reply.clone();
        if let Some(pieces) = parsed.pieces {
            self.pieces = pieces;
            self.dropped = parsed.dropped;
            if self.show_ghosts && !self.pieces.is_empty() {
                self.show();
            } else {
                self.hide();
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
    }

    fn copy(&mut self) {
        if self.pieces.is_empty() {
            return;
        }
        Clipboard.write(plan::preset_json(&self.pieces));
        self.copied = true;
    }

    fn suggest(&mut self, words: &str) {
        if self.asking {
            return;
        }
        self.prompt = Hotel.translate(words);
        self.ask();
    }

    fn draw_agent(&self, draw: &mut Sketch) {
        let tick = Clock.open_for().as_millis() as i64;
        let bob = if self.asking { ((tick / 180) % 2) as i32 } else { ((tick / 420) % 2) as i32 };
        let blink = !self.asking && ((tick / 2100) % 6 == 0);
        let look = match ((tick / 1200) % 4) as i32 {
            0 => -1,
            2 => 1,
            _ => 0,
        };
        let (body, light, shine, outline) = self.color.palette();
        let glow = Color::of(0xf7c948);
        let pale = Color::of(0xffe98a);
        draw.circle((24, 40), 8).color(outline).opacity(18);
        for (cx, cy, r) in [
            (24, 23 + bob, 16),
            (13, 17 + bob, 8),
            (35, 16 + bob, 8),
            (12, 28 + bob, 8),
            (36, 28 + bob, 8),
            (17, 35 + bob, 8),
            (31, 36 + bob, 8),
            (24, 10 + bob, 7),
        ] {
            draw.circle((cx, cy), r).color(outline);
        }
        for (cx, cy, r) in [
            (24, 23 + bob, 13),
            (13, 17 + bob, 6),
            (35, 16 + bob, 6),
            (12, 28 + bob, 6),
            (36, 28 + bob, 6),
            (17, 35 + bob, 6),
            (31, 36 + bob, 6),
            (24, 10 + bob, 5),
        ] {
            draw.circle((cx, cy), r).color(body);
        }
        draw.circle((17, 18 + bob), 5).color(light);
        draw.circle((14, 15 + bob), 3).color(shine);
        if blink {
            draw.rect((15 + look, 24 + bob), (5, 2)).color(outline);
            draw.rect((28 + look, 24 + bob), (5, 2)).color(outline);
        } else {
            let eye = if self.asking { 17 + bob } else { 21 + bob };
            for x0 in [15 + look, 28 + look] {
                draw.rect((x0 + 1, eye), (3, 1)).color(outline);
                draw.rect((x0, eye + 1), (5, 6)).color(outline);
                draw.rect((x0 + 1, eye + 7), (3, 1)).color(outline);
                draw.rect((x0 + 1, eye + 2), (2, 2)).color(Color::WHITE);
            }
        }
        if self.asking {
            let dots = ((tick / 220) % 4) as i32;
            for dot in 0..3 {
                if dot <= dots {
                    draw.circle((18 + dot * 6, 38 + bob), 2).color(pale);
                }
            }
        }
        let high = ((tick / 260) % 2) == 0;
        let sy = if high { 6 } else { 8 };
        draw.rect((38, sy), (4, 4)).color(glow);
        draw.rect((36, sy + 2), (8, 4)).color(glow);
        draw.rect((38, sy + 2), (4, 4)).color(pale);
    }
}

#[events]
impl Events for Aideas {
    fn started(&mut self, _: &Started) {
        let saved: Option<String> = Storage.load(KEY_FILE);
        if let Some(saved) = saved {
            self.api_key = saved;
        }
        if self.session.is_empty() {
            self.session = format!("ses_aideas_{}", Clock.seconds());
        }
    }

    fn room_entered(&mut self) {
        self.forget_plan();
    }

    fn web_reply(&mut self, reply: &WebReply) {
        if reply.tag != TAG {
            return;
        }
        self.finish(reply);
    }

    fn market_prices(&mut self, prices: &MarketPrices) {
        let Some(item) = self.waiting.take() else {
            return;
        };
        self.market_tick = self.market_tick.wrapping_add(1);
        let raw = std::mem::take(&mut self.waiting_raw);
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
impl Aideas {
    /// Plans a room with AI and copies it as a preset for Ezbuilder or Presets.
    #[window("Aideas", width = 380)]
    #[command("aideas")]
    #[toolbar("icon.png", "Open Aideas")]
    fn panel(&mut self, ui: &mut Ui) {
        ui.accent(Color::of(0x0f7794));
        ui.row(|ui| {
            ui.canvas(48, 46, |draw| self.draw_agent(draw));
            ui.column(|ui| {
                ui.text("Aideas").bold();
                if self.asking {
                    ui.text("Thinking…").small();
                } else {
                    ui.text("AI room assistant").small();
                }
            });
        });
        ui.separator();
        if self.api_key.trim().is_empty() {
            ui.text("Hi, I'm Aideas. Paste your OpenCode API key to start designing rooms.");
            let changed = ui
                .input("OpenCode API key", &mut self.api_key)
                .password()
                .longest(200)
                .help("Saved in a file of this plugin, not in its settings")
                .changed();
            if changed {
                Storage.save(KEY_FILE, &self.api_key);
            }
            return;
        }
        ui.fold("Settings", |ui| {
            let changed = ui
                .input("OpenCode API key", &mut self.api_key)
                .password()
                .longest(200)
                .help("Saved in a file of this plugin, not in its settings")
                .changed();
            if changed {
                Storage.save(KEY_FILE, &self.api_key);
            }
            ui.input("Model", &mut self.model).longest(80);
            ui.choice("Billing", &mut self.billing);
            ui.choice("Bot colour", &mut self.color);
            ui.toggle("Include my inventory", &mut self.send_inventory);
        });
        match Room.info() {
            Some(room) => {
                ui.text(format!("{} x {}", room.width, room.length)).small();
            }
            None => {
                ui.alert(Tone::Warning, "You are not in a room");
            }
        }
        let mut chosen: Option<&'static str> = None;
        ui.list(220, |ui| {
            if self.turns.is_empty() {
                ui.text("Hi, I'm Aideas. Tell me how you want your room and I'll draw it with ghosts so you can see it before building it.").small();
                if !self.asking {
                    ui.text("Try one of these").small();
                    for idea in [
                        "Design a cosy reading corner",
                        "Raise everything 2 blocks",
                        "Tell me what you would change here",
                    ] {
                        if ui.link(Hotel.translate(idea)).clicked() {
                            chosen = Some(idea);
                        }
                    }
                }
            }
            for (at, turn) in self.turns.iter().enumerate() {
                ui.id(at, |ui| {
                    ui.text(format!("You: {}", turn.ask)).bold();
                    ui.text(format!("Aideas: {}", turn.reply));
                });
            }
            if self.asking {
                ui.text("Thinking…").small();
            }
        });
        if let Some(idea) = chosen {
            self.suggest(idea);
        }
        if !self.error.is_empty() {
            ui.alert(Tone::Danger, self.error.clone());
        }
        if self.dropped > 0 {
            ui.alert(Tone::Warning, format!("{} pieces cannot be placed and were left out", self.dropped));
        }
        if !self.pieces.is_empty() {
            ui.row(|ui| {
                ui.text(format!("{} pieces", self.pieces.len())).bold();
                if ui.toggle("Show as ghosts", &mut self.show_ghosts).changed() {
                    if self.show_ghosts {
                        self.show();
                    } else {
                        self.hide();
                    }
                }
                if ui.button("Copy preset").main().clicked() {
                    self.copy();
                }
            });
            ui.fold("Pieces", |ui| {
                for (at, piece) in self.pieces.iter().enumerate() {
                    ui.id(at, |ui| {
                        ui.text(format!(
                            "{} · ({}, {}) · {}°",
                            piece.code,
                            piece.x,
                            piece.y,
                            piece.rotation * 45
                        ));
                    });
                }
            });
            if self.copied {
                ui.alert(
                    Tone::Good,
                    "Copied. Open Ezbuilder, choose From clipboard, and paste it. Presets reads it from presets.data.",
                );
            }
        }
        let ready = ui
            .input("Describe the room you want", &mut self.prompt)
            .lines(2)
            .longest(600)
            .placeholder("A cosy reading corner with what I have")
            .submitted();
        ui.row(|ui| {
            if ui.button("Send").main().busy(self.asking).clicked() {
                self.ask();
            }
            if ui.button("New chat").clicked() {
                self.forget_plan();
            }
        });
        if ready {
            self.ask();
        }
        ui.text("Aideas only plans; Ezbuilder or Presets builds it.").small();
    }
}
