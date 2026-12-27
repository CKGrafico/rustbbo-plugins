mod height;
mod pages;
mod states;

use plugins::prelude::*;

use height::FixedHeight;
use pages::{Entry, Pages};
use states::States;

const LONGEST_NAME: u32 = 14;
const FIRST_STATE: u32 = 100;
const STATE_COLUMNS: u32 = 4;
const MOST_AT_ONCE: usize = 8;
const STATES_HEIGHT: u32 = 108;
const MOST_LOOKS: u8 = 3;
const CHOOSER_COLUMNS: u32 = 6;
const CHOOSER_HEIGHT: u32 = 260;
const MOST_SHOWN: usize = 180;
const FULL: &str = "This page is full";
const MOST_LENT: usize = 100;
const MORE: &str = "There are more. Search by name";

/// Whether the furni of the slot in use goes already with the pointer.
#[derive(Default, Clone, Copy, PartialEq)]
enum Hold {
    #[default]
    Free,
    Waiting(u8),
    Held,
}

/// A bar over the chat box with the furni the player uses most, to place them one after another.
#[part]
pub struct QuickBar {
    #[default(true)]
    is_shown: bool,
    #[default(true)]
    is_in_menu: bool,
    pages: Pages,
    height: FixedHeight,
    #[skip]
    active: Option<usize>,
    #[skip]
    hold: Hold,
    #[skip]
    states: States,
    /// The slot whose menu is open.
    #[skip]
    changing: Option<usize>,
    /// The slot the player chooses a furni for.
    #[skip]
    choosing: Option<usize>,
    #[skip]
    search: String,
    /// What the Builders Club has for the last search.
    #[skip]
    lent: Vec<FurniClass>,
    #[skip]
    lent_for: Option<String>,
}

fn is_lent(class: &str) -> bool {
    Inventory.count(class) == 0 && Inventory.is_lent(class)
}

/// Takes a furni with the pointer, to leave it where the player releases the button.
fn take_one(class: &str, is_lent: bool) {
    if is_lent {
        Inventory.place_lent(class);
    } else if let Some(furni) = Inventory.find(class) {
        furni.place();
    }
}

/// The one before or after another among some, going round.
fn beside<T: Copy + PartialEq>(all: &[T], now: Option<T>, way: Way) -> Option<T> {
    let at = all.iter().position(|&one| Some(one) == now).unwrap_or_default();
    let steps = if way == Way::Back { all.len().checked_sub(1)? } else { 1 };
    all.get((at + steps) % all.len().max(1)).copied()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Back,
    On,
}

/// Something between two arrows, and the one the player has clicked.
fn arrows(ui: &mut Ui, tips: [&str; 2], between: impl FnOnce(&mut Ui)) -> Option<Way> {
    let mut way = None;
    ui.row(|ui| {
        if ui.image(image!("left.png")).tip(tips[0]).clicked() {
            way = Some(Way::Back);
        }
        between(ui);
        if ui.image(image!("right.png")).tip(tips[1]).clicked() {
            way = Some(Way::On);
        }
    });
    way
}

fn draw_look(ui: &mut Ui, entry: &mut Entry) {
    ui.text(&entry.name).bold().centred();
    let class = FurniClass { code: entry.class.clone(), ..FurniClass::default() };
    let sides = class.shape().map(|shape| shape.directions).unwrap_or_default();
    if sides.len() < 2 {
        ui.furni_view(&entry.class, entry.look).centred();
    } else if let Some(way) = arrows(ui, ["Turn left", "Turn right"], |ui| _ = ui.furni_view(&entry.class, entry.look).centred()) {
        entry.look.direction = beside(&sides, entry.look.direction, way);
    }
    let states = class.states();
    if states.len() < 2 || !Wired.can_edit() {
        return;
    }
    ui.text("State").small();
    if states.len() > MOST_AT_ONCE {
        ui.list(STATES_HEIGHT, |ui| draw_states(ui, entry, &states));
    } else {
        draw_states(ui, entry, &states);
    }
}

fn draw_states(ui: &mut Ui, entry: &mut Entry, states: &[i32]) {
    let now = entry.look.state.or(states.first().copied());
    ui.grid(STATE_COLUMNS, |ui| {
        for (place, &state) in (1..).zip(states) {
            let look = FurniLook { state: Some(state), ..entry.look };
            let slot = ui.slot(FIRST_STATE + place).label(place).furni_view(&entry.class, look).active(now == Some(state));
            if slot.touched() == Some(SlotTouch::Clicked) {
                entry.look.state = Some(state);
            }
        }
    });
}

#[events]
impl Events for QuickBar {
    fn room_left(&mut self) {
        self.height.free();
        self.states.forget();
    }

    fn place_furni(&mut self, place: &mut PlaceFurni) {
        self.height.placing(place);
        self.states.placing(place);
    }

    fn move_furni(&mut self, moved: &mut MoveFurni) {
        self.height.moving(moved);
    }

    fn furni_added(&mut self, added: &FurniAdded) {
        self.height.placed(&added.furni);
        self.states.placed(&added.furni);
    }

    fn furni_moved(&mut self, moved: &FurniMoved) {
        self.height.moved(&moved.furni);
    }
}

impl QuickBar {
    pub fn draw_options(&mut self, ui: &mut Ui) {
        if ui.toggle("Quick bar", &mut self.is_shown).changed() && !self.is_shown {
            self.leave();
            self.height.free();
        }
        if self.is_shown {
            ui.toggle("\"Add to the bar\" in the menu of furni", &mut self.is_in_menu);
        }
    }

    /// Leaves the furni of the slot in use.
    fn leave(&mut self) {
        if self.active.take().is_some() {
            Inventory.stop_placing();
        }
    }

    fn take(&mut self, slot: usize) {
        if !self.is_shown || self.active == Some(slot) {
            return self.leave();
        }
        let Some(entry) = self.pages.entry(slot) else { return };
        if entry.is_lent {
            Inventory.place_many_lent(&entry.class);
        } else {
            Inventory.place_many(&entry.class);
        }
        Furniture.carry_like(entry.look);
        self.states.carry(entry);
        (self.active, self.hold) = (Some(slot), Hold::Waiting(MOST_LOOKS));
    }

    /// Takes only one, to leave it where the player releases the button.
    fn pull(&mut self, slot: usize) {
        self.active = None;
        if let Some(entry) = self.pages.entry(slot) {
            take_one(&entry.class, entry.is_lent);
            Furniture.carry_like(entry.look);
            self.states.carry(entry);
        }
    }

    fn put(&mut self, slot: usize, class: &FurniClass, is_lent: bool, color: Option<Color>) {
        let look = FurniLook { color, ..FurniLook::default() };
        self.pages.put(slot, Entry { class: class.code.clone(), name: class.name.clone(), is_lent, look });
        self.active = None;
    }

    /// Forgets the slot in use when the player has placed the last one or has pressed Escape.
    fn follow_pointer(&mut self) {
        let Some(entry) = self.active.and_then(|slot| self.pages.entry(slot)) else { return };
        let is_held = Inventory.carried().is_some_and(|carried| carried.class().is_some_and(|class| class.code == entry.class));
        self.hold = match self.hold {
            _ if is_held => Hold::Held,
            Hold::Waiting(looks) if looks > 0 => Hold::Waiting(looks - 1),
            _ => Hold::Free,
        };
        if self.hold == Hold::Free {
            self.active = None;
        }
    }

    fn draw_slot(&self, ui: &mut Ui, slot: usize) -> Option<SlotTouch> {
        let number = slot as u32 + 1;
        let Some(entry) = self.pages.entry(slot) else {
            return ui.slot(number).label(number).tip("Add a furni").touched();
        };
        let shown = ui.slot(number).label(number).furni(&entry.class).color(entry.look.color).active([self.active, self.changing].contains(&Some(slot)));
        let shown = shown.tip(format!("{} (Alt + {number})", entry.name));
        match entry.is_lent {
            true if Inventory.is_lent(&entry.class) => shown.mark(image!("helmet.png")).touched(),
            true => shown.count(0).touched(),
            false => shown.count(Inventory.count(&entry.class)).touched(),
        }
    }

    fn choose(&mut self, slot: usize) {
        (self.choosing, self.search) = (Some(slot), String::new());
        Self::CHOOSER.open();
    }

    fn draw_menu(&mut self, ui: &mut Ui, slot: usize) {
        let mut is_open = self.changing == Some(slot);
        let (mut is_changed, mut is_taken_off) = (false, false);
        ui.popup(&mut is_open, |ui| {
            if let Some(entry) = self.pages.entry_mut(slot) {
                draw_look(ui, entry);
            }
            ui.grid(2, |ui| {
                is_changed = ui.row(|ui| _ = ui.text("Change").centred()).clicked();
                is_taken_off = ui.row(|ui| _ = ui.text("Take off").centred()).clicked();
            });
        });
        if is_changed {
            self.choose(slot);
        }
        if is_taken_off {
            self.pages.clear(slot);
        }
        if self.changing == Some(slot) && (is_changed || is_taken_off || !is_open) {
            self.changing = None;
        }
    }

    fn draw_pages(&mut self, ui: &mut Ui) {
        ui.group("", |ui| {
            let mut name = self.pages.name().unwrap_or_default().to_owned();
            let number = self.pages.number();
            let is_written = ui.id(number, |ui| {
                let field = ui.input("", &mut name).placeholder(format!("Page {number}")).longest(LONGEST_NAME);
                field.tip("Name of the page").changed()
            });
            if is_written {
                self.pages.rename(name);
            }
            if self.pages.count() > 1 {
                if ui.image(image!("left.png")).tip("Previous page").clicked() {
                    self.pages.back();
                    self.active = None;
                }
                ui.text(format!("{}/{}", self.pages.number(), self.pages.count())).small();
            }
            let next = if self.pages.grows() {
                ui.image(image!("plus.png")).tip("Add a page")
            } else {
                ui.image(image!("right.png")).tip("Next page")
            };
            if next.clicked() {
                self.pages.next();
                self.active = None;
            }
        });
    }

    fn draw_own(&self, ui: &mut Ui) -> Option<(FurniClass, bool)> {
        let wanted = self.search.to_lowercase();
        let mut kinds = Inventory.kinds();
        kinds.retain(|kind| kind.class.name.to_lowercase().contains(&wanted));
        let mut chosen = None;
        ui.list(CHOOSER_HEIGHT, |ui| {
            if kinds.is_empty() {
                let words = match self.search.as_str() {
                    "" => "You have no furni in your inventory".to_owned(),
                    search => format!("You have no furni with \"{search}\""),
                };
                ui.text(words).centred();
            }
            ui.grid(CHOOSER_COLUMNS, |ui| {
                for (number, kind) in (1..).zip(kinds.iter().take(MOST_SHOWN)) {
                    let touch = ui.id(&kind.class.code, |ui| {
                        let slot = ui.slot(number).furni(&kind.class.code).tip(&kind.class.name);
                        if kind.count > 1 { slot.count(kind.count).touched() } else { slot.touched() }
                    });
                    match touch {
                        Some(SlotTouch::Clicked) => chosen = Some((kind.class.clone(), false)),
                        Some(SlotTouch::PulledOut) => take_one(&kind.class.code, false),
                        _ => {}
                    }
                }
            });
            if kinds.len() > MOST_SHOWN {
                ui.text(MORE).small();
            }
        });
        chosen
    }

    fn draw_lent(&mut self, ui: &mut Ui) -> Option<(FurniClass, bool)> {
        if self.lent_for.as_ref() != Some(&self.search) {
            self.lent = Inventory.search_lent(&self.search);
            self.lent_for = Some(self.search.clone());
        }
        let mut chosen = None;
        ui.list(CHOOSER_HEIGHT, |ui| {
            match self.lent.first() {
                None => drop(ui.text(format!("The Builders Club has no furni with \"{}\"", self.search)).centred()),
                Some(first) if !Inventory.is_lent(&first.code) => {
                    ui.text("You cannot place them in this room now").small();
                }
                Some(_) => {}
            }
            ui.grid(CHOOSER_COLUMNS, |ui| {
                for (number, class) in (1..).zip(&self.lent) {
                    match ui.id(&class.code, |ui| ui.slot(number).furni(&class.code).tip(&class.name).touched()) {
                        Some(SlotTouch::Clicked) => chosen = Some((class.clone(), true)),
                        Some(SlotTouch::PulledOut) => take_one(&class.code, true),
                        _ => {}
                    }
                }
            });
            if self.lent.len() >= MOST_LENT {
                ui.text(MORE).small();
            }
        });
        chosen
    }

    fn follow(&mut self, slot: usize, touch: SlotTouch) {
        match touch {
            SlotTouch::Clicked if self.pages.entry(slot).is_none() => {
                self.choose(slot);
            }
            SlotTouch::Clicked => self.take(slot),
            SlotTouch::PulledOut => self.pull(slot),
            SlotTouch::ClickedRight if self.pages.entry(slot).is_some() => {
                self.leave();
                self.changing = (self.changing != Some(slot)).then_some(slot);
            }
            SlotTouch::Dropped(Carried::Furni(class)) => self.put(slot, &class, false, None),
            SlotTouch::Dropped(Carried::Lent { class, color }) => self.put(slot, &class, true, color),
            SlotTouch::Dropped(_) => Notifications.show("The bar only takes furni"),
            SlotTouch::Moved(from) if from < FIRST_STATE => {
                self.pages.swap(from as usize - 1, slot);
                self.active = None;
            }
            _ => {}
        }
    }
}

#[actions]
impl QuickBar {
    #[panel(Panel::Bottom, "Quick bar", if self.is_shown)]
    fn bar(&mut self, ui: &mut Ui) {
        self.follow_pointer();
        if let Some(entry) = self.active.and_then(|slot| self.pages.entry(slot)) {
            ui.title(format!("{} - Esc to stop", entry.name));
        }
        let mut touched = None;
        for slot in 0..Pages::SLOTS {
            if let Some(touch) = self.draw_slot(ui, slot) {
                touched = Some((slot, touch));
            }
            self.draw_menu(ui, slot);
        }
        self.draw_pages(ui);
        self.height.draw(ui);
        if let Some((slot, touch)) = touched {
            self.follow(slot, touch);
        }
    }

    #[window("Choose a furni", width = 314)]
    fn chooser(&mut self, ui: &mut Ui) {
        ui.input("", &mut self.search).placeholder("Search by name");
        let mut chosen = None;
        ui.tab("My furni", |ui| chosen = self.draw_own(ui));
        ui.tab("Builders Club", |ui| chosen = self.draw_lent(ui));
        if let Some((class, is_lent)) = chosen {
            match self.choosing.take().or(self.pages.free()) {
                Some(slot) => self.put(slot, &class, is_lent, None),
                None => Notifications.show(FULL),
            }
            Self::CHOOSER.close();
        }
    }

    /// Adds a furni of the room to the first free slot of the quick bar.
    #[menu(Menu::Furni, "Add to the bar", if self.is_shown && self.is_in_menu)]
    fn add(&mut self, furni: Furni) {
        match self.pages.free() {
            Some(slot) => self.put(slot, &furni.class, is_lent(&furni.class.code), furni.color()),
            None => Notifications.show(FULL),
        }
    }

    /// Fixes the height of what you place or move, or frees it.
    #[key(Modifier::Alt, Key::H, if self.is_shown)]
    fn fix_height(&mut self) {
        self.height.turn();
    }

    /// Raises the fixed height.
    #[key(Modifier::Alt, Key::Up, if self.height.fixed().is_some())]
    fn raise(&mut self) {
        self.height.raise();
    }

    /// Lowers the fixed height.
    #[key(Modifier::Alt, Key::Down, if self.height.fixed().is_some())]
    fn lower(&mut self) {
        self.height.lower();
    }

    /// Hides the quick bar, or shows it again.
    #[key(Modifier::Alt, Key::Digit0)]
    fn show_or_hide(&mut self) {
        self.is_shown = !self.is_shown;
        if !self.is_shown {
            self.leave();
            self.height.free();
            Notifications.show("Quick bar hidden. The same key shows it again");
        }
    }

    /// Slot 1 of the quick bar.
    #[key(Modifier::Alt, Key::Digit1, if self.is_shown)]
    fn first(&mut self) {
        self.take(0);
    }

    /// Slot 2 of the quick bar.
    #[key(Modifier::Alt, Key::Digit2, if self.is_shown)]
    fn second(&mut self) {
        self.take(1);
    }

    /// Slot 3 of the quick bar.
    #[key(Modifier::Alt, Key::Digit3, if self.is_shown)]
    fn third(&mut self) {
        self.take(2);
    }

    /// Slot 4 of the quick bar.
    #[key(Modifier::Alt, Key::Digit4, if self.is_shown)]
    fn fourth(&mut self) {
        self.take(3);
    }

    /// Slot 5 of the quick bar.
    #[key(Modifier::Alt, Key::Digit5, if self.is_shown)]
    fn fifth(&mut self) {
        self.take(4);
    }

    /// Slot 6 of the quick bar.
    #[key(Modifier::Alt, Key::Digit6, if self.is_shown)]
    fn sixth(&mut self) {
        self.take(5);
    }

    /// Slot 7 of the quick bar.
    #[key(Modifier::Alt, Key::Digit7, if self.is_shown)]
    fn seventh(&mut self) {
        self.take(6);
    }

    /// Slot 8 of the quick bar.
    #[key(Modifier::Alt, Key::Digit8, if self.is_shown)]
    fn eighth(&mut self) {
        self.take(7);
    }

    /// Slot 9 of the quick bar.
    #[key(Modifier::Alt, Key::Digit9, if self.is_shown)]
    fn ninth(&mut self) {
        self.take(8);
    }
}

#[cfg(test)]
mod tests;
