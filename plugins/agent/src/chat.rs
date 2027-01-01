use plugins::prelude::*;

use crate::plan::FloorProposal;
use crate::{Agent, CARD_BORDER, CARD_BG, KEY_FILE, MarketCard, USER_BG};

impl Agent {
    pub(crate) fn draw_panel(&mut self, ui: &mut Ui) {
        ui.accent(Color::of(0x0f7794));
        self.draw_top(ui);
        ui.separator();
        if self.api_key.trim().is_empty() {
            self.draw_onboarding(ui);
            return;
        }
        self.draw_settings(ui);
        self.draw_room_state(ui);
        if !self.error.is_empty() {
            ui.alert(Tone::Danger, self.error.clone());
        }
        if self.dropped > 0 {
            ui.alert(Tone::Warning, format!("{} pieces cannot be placed and were left out", self.dropped));
        }
        if !self.missing.is_empty() {
            let list: Vec<String> = self.missing.iter().take(6).map(|(code, count)| format!("{count} x {code}")).collect();
            ui.alert(Tone::Warning, format!("Not enough in the room, inventory or Builders Club: {}", list.join(", ")));
        }
        if self.door_blocked {
            ui.alert(Tone::Warning, "A piece is on the door tile; leave it free to walk in.");
        }
        if self.wired_dropped > 0 {
            ui.alert(Tone::Warning, format!("{} wired settings were left out", self.wired_dropped));
        }
        self.draw_conversation(ui);
        self.draw_command_card(ui);
        self.draw_shop_card(ui);
        self.draw_floor_card(ui);
        self.draw_market_card(ui);
        self.draw_value_card(ui);
        self.draw_plan_card(ui);
        self.draw_composer(ui);
        ui.text("Agent only plans; Ezbuilder or Presets builds it.").small();
    }

    fn draw_top(&mut self, ui: &mut Ui) {
        ui.row(|ui| {
            ui.canvas(48, 46, |draw| self.draw_agent(draw));
            ui.column(|ui| {
                ui.text("Agent").bold();
                if self.asking {
                    ui.text("Thinking…").small();
                } else {
                    ui.text("AI room assistant").small();
                }
            });
        });
    }

    fn draw_onboarding(&mut self, ui: &mut Ui) {
        ui.text("Hi, I'm Agent. Paste your OpenCode API key to start designing rooms.");
        let changed = ui
            .input("OpenCode API key", &mut self.api_key)
            .password()
            .longest(200)
            .help("Saved in a file of this plugin, not in its settings")
            .changed();
        if changed {
            Storage.save(KEY_FILE, &self.api_key);
            if !self.api_key.trim().is_empty() && !self.models_asked {
                self.models_asked = true;
                self.load_models();
            }
        }
    }

    fn draw_settings(&mut self, ui: &mut Ui) {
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
            let options = self.model_options();
            let mut refresh = false;
            ui.row(|ui| {
                ui.pick_text("Model", &mut self.model, &options);
                if ui.button("Refresh models").busy(self.loading_models).clicked() {
                    refresh = true;
                }
            });
            if refresh {
                self.load_models();
            }
            if !self.models_error.is_empty() {
                ui.alert(Tone::Warning, self.models_error.clone());
            }
            ui.choice("Billing", &mut self.billing);
            ui.choice("Bot shape", &mut self.shape);
            ui.choice("Bot colour", &mut self.color);
            ui.toggle("Include my inventory", &mut self.send_inventory);
            ui.toggle("Include Builders Club", &mut self.use_club);
            let hidden = ui.toggle("Hide the room behind the blueprints", &mut self.hide_room).changed();
            if hidden && !self.hide_room {
                Things::Furni.clean();
            } else if hidden && self.hide_room && self.ghosts {
                Things::Furni.hide();
            }
            ui.fold("Sources", |ui| {
                ui.text("Furniture and wired knowledge is based on these fan sites:").small();
                for (name, address) in [
                    ("WiredSnippets", "https://wiredsnippets.com/"),
                    ("Habbox Wiki", "https://habboxwiki.com/"),
                    ("HabbOne Furnidex", "https://www.habbone.fr/furnidex"),
                    ("HabbOne WIRED Wiki", "https://www.habbone.fr/wiki/wired"),
                    ("HabboBites Wired Guides", "https://www.habbobites.com/articles/wired-guides"),
                    ("EASYWIRED", "https://www.easywired.de/"),
                    ("Habborator Furniture Charts", "https://habborator.org/furniture/"),
                ] {
                    if ui.link(name).clicked() {
                        Web.open(address);
                    }
                }
            });
        });
    }

    fn draw_room_state(&mut self, ui: &mut Ui) {
        match Room.info() {
            Some(room) => {
                ui.row(|ui| {
                    ui.text(format!("{} x {}", room.width, room.length)).small();
                    if let Some(room_owner) = room.owner.strip_prefix('@') {
                        let _ = room_owner;
                    }
                });
            }
            None => {
                ui.alert(Tone::Warning, "You are not in a room");
            }
        }
    }

    fn draw_conversation(&mut self, ui: &mut Ui) {
        let turns = self.turns.clone();
        let asking = self.asking;
        let mut chosen: Option<&'static str> = None;
        ui.list(140, |ui| {
            if turns.is_empty() {
                ui.boxed(|ui| {
                    ui.text("Hi, I'm Agent. Tell me how you want your room and I'll draw it with blueprints so you can see it before building it.");
                })
                .color(USER_BG)
                .round(10)
                .padding(10);
                if !asking {
                    ui.text("Try one of these").small();
                    ui.grid(1, |ui| {
                        for idea in [
                            "Design a cosy reading corner",
                            "Raise everything 2 blocks",
                            "Tell me what you would change here",
                        ] {
                            let clicked = ui
                                .boxed(|ui| {
                                    ui.text(Hotel.translate(idea));
                                })
                                .color(CARD_BG)
                                .border(CARD_BORDER)
                                .round(8)
                                .padding(8)
                                .clicked();
                            if clicked {
                                chosen = Some(idea);
                            }
                        }
                    });
                }
            }
            for (at, turn) in turns.iter().enumerate() {
                ui.id(at, |ui| {
                    ui.boxed(|ui| {
                        ui.text("You").small();
                        ui.text(&turn.ask);
                    })
                    .color(USER_BG)
                    .round(10)
                    .padding(8);
                    ui.space(4);
                    ui.boxed(|ui| {
                        ui.text("Agent").small();
                        ui.text(&turn.reply);
                    })
                    .color(CARD_BG)
                    .border(CARD_BORDER)
                    .round(10)
                    .padding(8);
                    ui.space(6);
                });
            }
            if asking {
                ui.boxed(|ui| {
                    ui.text("Thinking…");
                })
                .color(USER_BG)
                .round(10)
                .padding(8);
            }
        });
        if let Some(idea) = chosen {
            self.suggest(idea);
        }
    }

    fn draw_command_card(&mut self, ui: &mut Ui) {
        let Some(suggestion) = self.suggestion.clone() else {
            return;
        };
        let copied = self.command_copied;
        let mut copy = false;
        ui.boxed(|ui| {
            ui.text("Suggested plugin").small();
            ui.text(format!("{} · {}", suggestion.name, suggestion.run)).bold();
            let label = if copied { "Copied" } else { "Copy command" };
            if ui.button(label).clicked() {
                copy = true;
            }
        })
        .color(USER_BG)
        .border(CARD_BORDER)
        .round(10)
        .padding(8);
        if copy {
            Clipboard.write(suggestion.run.clone());
            self.command_copied = true;
        }
    }

    fn draw_shop_card(&mut self, ui: &mut Ui) {
        let Some(code) = self.shop.clone() else {
            return;
        };
        let mut open = false;
        ui.boxed(|ui| {
            ui.text(format!("Shop · {}", code)).bold();
            if ui.button("Open in shop").clicked() {
                open = true;
            }
        })
        .color(CARD_BG)
        .border(CARD_BORDER)
        .round(10)
        .padding(8);
        if open {
            Shop.open_furni(code);
        }
    }

    fn draw_value_card(&mut self, ui: &mut Ui) {
        let Some(report) = self.value_report.clone() else {
            return;
        };
        let mut rows: Vec<(String, i32, i32, i32)> = Vec::new();
        let mut total = 0i32;
        for item in &report.items {
            if let Some(&(average, _lowest, _offers)) = report.prices.get(&item.code) {
                let line = average * item.count;
                total += line;
                rows.push((item.name.clone(), item.count, average, line));
            }
        }
        ui.boxed(|ui| {
            ui.text("Room value").bold();
            if rows.is_empty() {
                ui.text("Asking the marketplace…").small();
            } else {
                ui.text(format!("Estimated total: {} credits", total)).bold();
                ui.text(format!("Priced {} of {} kinds", rows.len(), report.items.len())).small();
                let table_rows = rows.clone();
                ui.table(&table_rows, |table| {
                    table.column("Furni", |row| row.0.clone());
                    table.column("Count", |row| row.1);
                    table.column("Average", |row| row.2);
                    table.column("Total", |row| row.3);
                })
                .height(110);
            }
        })
        .color(CARD_BG)
        .border(CARD_BORDER)
        .round(10)
        .padding(8);
    }

    fn draw_floor_card(&mut self, ui: &mut Ui) {
        let Some(floor) = self.floor.clone() else {
            return;
        };
        let editor_open = FloorEditor.plan().is_some();
        let can_save = FloorEditor.can_save();
        let previewed = self.floor_previewed;
        let mut open = false;
        let mut preview = false;
        let mut save = false;
        let mut discard = false;
        ui.boxed(|ui| {
            ui.text("Floor plan").bold();
            floor_preview(ui, &floor);
            if !editor_open {
                if ui.button("Open floor editor").clicked() {
                    open = true;
                }
            } else if !previewed {
                if ui.button("Preview floor").main().clicked() {
                    preview = true;
                }
            } else {
                if !can_save {
                    ui.text("The floor editor cannot save yet").small();
                }
                if ui.button("Save floor to the room").main().busy(!can_save).clicked() {
                    save = true;
                }
            }
            if ui.button("Discard floor plan").clicked() {
                discard = true;
            }
        })
        .color(CARD_BG)
        .border(CARD_BORDER)
        .round(10)
        .padding(8);
        if open {
            Page::FloorEditor.open();
        } else if preview {
            if let Some(base) = FloorEditor.plan() {
                let door = floor.door.or_else(|| base.door.map(|tile| (tile.x, tile.y))).map(|(x, y)| Tile { x, y });
                let door_direction = floor
                    .door_direction
                    .and_then(|direction| Direction::ALL.get(direction as usize).copied())
                    .unwrap_or(base.door_direction);
                let plan = FloorPlan { rows: floor.rows.clone(), door, door_direction };
                FloorEditor.set_plan(&plan);
                self.floor_previewed = true;
            } else {
                Page::FloorEditor.open();
            }
        } else if save {
            if FloorEditor.can_save() {
                FloorEditor.save();
                self.floor = None;
                self.floor_previewed = false;
            }
        } else if discard {
            self.floor = None;
            self.floor_previewed = false;
        }
    }

    fn draw_market_card(&mut self, ui: &mut Ui) {
        let Some(market) = self.market.clone() else {
            return;
        };
        ui.boxed(|ui| {
            ui.text(format!("Marketplace · {}", market.name)).bold();
            ui.grid(3, |ui| {
                metric(ui, "Average", market.average);
                metric(ui, "Lowest", market.lowest);
                metric(ui, "Offers", market.offers);
            });
            if !market.days.is_empty() {
                ui.text("Recent sales").small();
                market_chart(ui, &market);
                let days = market.days.clone();
                ui.table(&days, |table| {
                    table.column("Days ago", |day| day.0);
                    table.column("Average price", |day| day.1);
                    table.column("Sold", |day| day.2);
                })
                .height(80);
            }
        })
        .color(CARD_BG)
        .border(CARD_BORDER)
        .round(10)
        .padding(8);
    }

    fn draw_plan_card(&mut self, ui: &mut Ui) {
        if self.pieces.is_empty() && self.wired.boxes() == 0 {
            return;
        }
        ui.boxed(|ui| {
            ui.grid(3, |ui| {
                metric(ui, "Pieces", self.pieces.len() as i32);
                metric(ui, "Wired boxes", self.wired.boxes() as i32);
                metric(ui, "Variables", self.wired.variables_map.len() as i32);
            });
            let mut toggle = false;
            let mut copy = false;
            let mut another = false;
            ui.row(|ui| {
                if ui.toggle("Show as blueprints", &mut self.show_ghosts).changed() {
                    toggle = true;
                }
                if ui.button("Copy preset").main().clicked() {
                    copy = true;
                }
                if ui.button("Another idea").busy(self.asking).clicked() {
                    another = true;
                }
            });
            if toggle {
                if self.show_ghosts {
                    self.show();
                } else {
                    self.hide();
                }
            }
            if copy {
                self.copy();
            }
            if another {
                self.propose_another();
            }
            if self.copied {
                ui.alert(
                    Tone::Good,
                    "Copied. Open Ezbuilder, choose From clipboard, and paste it. Presets reads it from presets.data.",
                );
            }
            if !self.saved.is_empty() {
                ui.alert(Tone::Good, format!("Saved {} in this plugin's folder", self.saved));
            }
            if !self.pieces.is_empty() {
                ui.fold("Pieces", |ui| {
                    for (at, piece) in self.pieces.iter().enumerate() {
                        ui.id(at, |ui| {
                            let line = if piece.z > 0.0 {
                                format!("{} · ({}, {}) · {}° · z{}", piece.code, piece.x, piece.y, piece.rotation * 45, piece.z)
                            } else {
                                format!("{} · ({}, {}) · {}°", piece.code, piece.x, piece.y, piece.rotation * 45)
                            };
                            ui.text(line);
                        });
                    }
                });
            }
        })
        .color(CARD_BG)
        .border(CARD_BORDER)
        .round(10)
        .padding(8);
    }

    fn draw_composer(&mut self, ui: &mut Ui) {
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
    }
}

fn metric(ui: &mut Ui, label: &str, value: i32) {
    ui.boxed(|ui| {
        ui.text(value.to_string()).bold();
        ui.text(label).small();
    })
    .color(USER_BG)
    .round(8)
    .padding(6);
}

fn floor_preview(ui: &mut Ui, floor: &FloorProposal) {
    let rows = floor.rows.clone();
    let cols = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let tile = (380 / cols as u32).clamp(4, 12);
    let width = tile * cols as u32;
    let height = tile * rows.len().max(1) as u32;
    ui.canvas(width, height, move |draw| {
        for (y, row) in rows.iter().enumerate() {
            for (x, cell) in row.iter().enumerate() {
                let color = match cell {
                    Some(height) => FloorPlan::color(*height),
                    None => Color::of(0x24343c),
                };
                draw.rect(((x as u32 * tile) as i32, (y as u32 * tile) as i32), (tile.saturating_sub(1), tile.saturating_sub(1))).color(color);
            }
        }
    });
}

fn market_chart(ui: &mut Ui, market: &MarketCard) {
    let days = market.days.clone();
    if days.is_empty() {
        return;
    }
    let widest = days.iter().map(|day| day.1).max().unwrap_or(1).max(1);
    let width = 380u32;
    let slot = width / days.len() as u32;
    ui.canvas(width, 68, move |draw| {
        let baseline = 64u32;
        draw.rect((0, baseline as i32), (width, 1)).color(CARD_BORDER);
        for (at, day) in days.iter().enumerate() {
            let price = day.1.max(0) as u32;
            let bar = (price * 56 / widest as u32).clamp(1, 56);
            let left = at as u32 * slot + 2;
            let wide = slot.saturating_sub(4).max(1);
            draw.rect((left as i32, (baseline - bar) as i32), (wide, bar)).color(Color::of(0x2fa8c9));
        }
    });
}
