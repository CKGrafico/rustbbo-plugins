mod area;
mod tile;

use std::collections::{HashSet, VecDeque};

use plugins::prelude::*;

pub use area::Area;
use tile::{Borrowed, Found, Pick, Source, Spot, is_stacking};

const MOST_WAITING: usize = 40;
const GHOST: u8 = 55;
const HIGHEST: f32 = 80.0;

/// A furni the player has already left somewhere, until the hotel puts it there.
#[derive(Debug, Clone, PartialEq)]
struct Job {
    class: FurniClass,
    tile: Tile,
    look: FurniLook,
    is_lent: bool,
    /// The height the player wrote. Nothing to leave it on what there is.
    fixed: Option<f32>,
    /// How high it is expected to be.
    height: f32,
    ghost: GhostId,
}

impl Job {
    fn direction(&self) -> Direction {
        self.look.direction.unwrap_or_default()
    }

    fn area(&self) -> Area {
        Area::of(&self.class, self.tile, self.direction())
    }

    fn top(&self) -> f32 {
        self.height + thickness(&self.class)
    }

    fn is(&self, furni: &Furni) -> bool {
        furni.class.code == self.class.code && furni.tile == Some(self.tile)
    }
}

/// What the hotel has been asked for and has not answered yet.
#[derive(Debug, Clone, Default, PartialEq)]
enum Step {
    #[default]
    Nothing,
    /// The inventory, which can be long, to know whether it has what is needed.
    Load,
    /// The stacking tile, brought from the inventory or the Builders Club.
    Bring { code: &'static str, at: Tile },
    /// The stacking tile where it has to be.
    Move(Spot),
    /// The furni.
    Place,
}

/// What it is waiting for after asking for something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// The answer of the hotel.
    Hotel,
    /// A stacking tile that was asked for, which can take longer.
    Tile,
    /// The inventory, which can take much longer.
    Inventory,
    /// Another furni of the player, before the stacking tile goes back.
    Player,
}

/// Leaves furni where the hotel does not let them be, with a stacking tile. They wait in a line, each with its ghost.
#[saved]
pub struct Stacker {
    pub source: Source,
    #[skip]
    is_on: bool,
    #[skip]
    line: VecDeque<Job>,
    #[skip]
    step: Step,
    #[skip]
    borrowed: Option<Borrowed>,
}

pub fn thickness(class: &FurniClass) -> f32 {
    class.shape().map_or(0.0, |shape| shape.height)
}

fn rounded(height: f32) -> f32 {
    (height.clamp(0.0, HIGHEST) * 100.0).round() / 100.0
}

/// How high something would rest on an area. Where a stacking tile lies, the room only says the height of that tile.
fn top_of(area: Area) -> f32 {
    let (tiles, furni): (Vec<_>, Vec<_>) =
        Furniture.all().into_iter().filter(|furni| furni.tile.is_some()).partition(|furni| is_stacking(&furni.class));
    let covers = |furni: &Furni| Area::standing(furni).is_some_and(|other| other.meets(area));
    let floor = area.tiles().filter_map(|tile| Room.floor_height(tile)).fold(0.0, f32::max);
    if tiles.iter().any(covers) {
        furni.iter().filter(|furni| covers(furni)).map(|furni| furni.height + thickness(&furni.class)).fold(floor, f32::max)
    } else {
        area.tiles().filter_map(|tile| Room.height(tile)).fold(floor, f32::max)
    }
}

/// The free place of the room that is furthest from where a stacking tile is, away from the door.
fn free_place(tile: &Furni) -> Option<Tile> {
    let here = Area::standing(tile)?;
    let others = Furniture.all().into_iter().filter(|furni| furni.id != tile.id);
    let mut taken: HashSet<Tile> = others.filter_map(|furni| Area::standing(&furni)).flat_map(Area::tiles).collect();
    taken.extend(Room.info().and_then(|room| room.door));
    let floor = Room.tiles();
    let free: HashSet<Tile> = floor.iter().copied().filter(|tile| !taken.contains(tile)).collect();
    let is_free = |from: &Tile| Area { from: *from, ..here }.tiles().all(|tile| free.contains(&tile));
    floor.into_iter().filter(is_free).max_by_key(|place| place.distance_to(here.from))
}

impl Stacker {
    pub fn is_on(&self) -> bool {
        self.is_on
    }

    pub fn turn_on(&mut self) {
        self.is_on = true;
        Furniture.carry_anywhere();
        // Asking makes it come, so that it is there when it is needed.
        _ = Inventory.is_loaded(Belongings::Furni);
    }

    /// Forgets what has not been placed yet, and puts the stacking tile back.
    pub fn turn_off(&mut self) {
        if std::mem::take(&mut self.is_on) {
            Furniture.carry_where_it_fits();
        }
        self.give_up();
    }

    /// Leaves out what waits. A stacking tile that is on its way is still expected, to use that one the next time.
    fn give_up(&mut self) {
        self.line.drain(..).for_each(|job| job.ghost.remove());
        if !matches!(self.step, Step::Bring { .. }) {
            self.step = Step::Nothing;
            self.put_back();
        }
    }

    /// The hotel has not answered. Whether something was left without being placed.
    pub fn lose_patience(&mut self) -> bool {
        let had_something = !self.line.is_empty();
        self.step = Step::Nothing;
        self.give_up();
        had_something
    }

    /// The room is not there any more.
    pub fn leave_room(&mut self) {
        self.line.clear();
        (self.step, self.borrowed) = (Step::Nothing, None);
        if std::mem::take(&mut self.is_on) {
            Furniture.carry_where_it_fits();
        }
    }

    /// Whether it puts this furni in its line instead of letting it be placed as always.
    pub fn takes(&mut self, place: &mut PlaceFurni, fixed: Option<f64>) -> bool {
        let Some((class, tile)) = place.class.clone().zip(place.tile).filter(|_| self.is_on) else { return false };
        if is_stacking(&class) {
            return false;
        }
        let area = Area::of(&class, tile, place.direction);
        if place.fits() && self.is_free(area) {
            return false;
        }
        place.cancel();
        if self.line.len() >= MOST_WAITING {
            Notifications.show("Wait until some of them are placed");
            return true;
        }
        let carried = Inventory.carried();
        let is_lent = matches!(carried, Some(Carried::Lent { .. }));
        let color = if let Some(Carried::Lent { color, .. }) = carried { color } else { None };
        let left = if is_lent { usize::MAX } else { (Inventory.count(&class.code) as usize).saturating_sub(self.promised(&class)) };
        if left == 0 && Inventory.is_loaded(Belongings::Furni) {
            Inventory.stop_placing();
            return true;
        }
        let fixed = fixed.map(|height| rounded(height as f32));
        let height = fixed.unwrap_or_else(|| self.next_height(area));
        let ghost = class.ghost(tile).direction(place.direction).height(height).opacity(GHOST).show();
        let look = FurniLook { direction: Some(place.direction), state: None, color };
        self.line.push_back(Job { class, tile, look, is_lent, fixed, height, ghost });
        if left == 1 {
            Inventory.stop_placing();
        }
        true
    }

    /// How many of a kind of the inventory are already in the line.
    fn promised(&self, class: &FurniClass) -> usize {
        self.line.iter().filter(|job| !job.is_lent && job.class.code == class.code).count()
    }

    /// Whether neither the stacking tile nor something of the line is there.
    fn is_free(&self, area: Area) -> bool {
        let is_covered = self.in_use().and_then(|tile| Area::standing(&tile)).is_some_and(|tile| tile.meets(area));
        !is_covered && !self.line.iter().any(|job| job.area().meets(area))
    }

    fn next_height(&self, area: Area) -> f32 {
        let expected = self.line.iter().filter(|job| job.area().meets(area)).map(Job::top);
        rounded(expected.fold(top_of(area), f32::max))
    }

    fn in_use(&self) -> Option<Furni> {
        let tile = self.borrowed.as_ref().and_then(|tile| Furniture.with_id(tile.id));
        tile.filter(|tile| self.source.takes(tile))
    }

    /// Asks the hotel for the next thing, when it has answered the last one.
    pub fn go_on(&mut self) -> Option<Wait> {
        if self.step != Step::Nothing {
            return None;
        }
        let Some(job) = self.line.front() else { return self.borrowed.is_some().then_some(Wait::Player) };
        let (area, in_use) = (job.area(), self.in_use());
        let is_missing = !job.is_lent && Inventory.count(&job.class.code) == 0;
        let pick = self.source.choose(area, in_use.as_ref());
        if (is_missing || pick.is_none()) && !Inventory.is_loaded(Belongings::Furni) {
            self.step = Step::Load;
            Notifications.show("Your inventory is still loading. They will be placed when it is here");
            return Some(Wait::Inventory);
        }
        let Some(Pick { found, code, at, direction }) = pick else {
            Notifications.show("You need a stacking tile that covers this furni");
            self.give_up();
            return None;
        };
        if !matches!(&found, Found::InTheRoom(tile) if in_use.is_some_and(|used| used.id == tile.id)) {
            self.put_back();
            self.borrowed = None;
        }
        match found {
            Found::InTheRoom(tile) => {
                self.raise(&tile, at, direction);
                return Some(Wait::Hotel);
            }
            Found::Mine(tile) => tile.place_looking(at, direction),
            Found::Lent(name) => Inventory.place_lent_at(name, at, FurniLook { direction: Some(direction), ..FurniLook::default() }),
        }
        self.step = Step::Bring { code, at };
        Some(Wait::Tile)
    }

    /// The inventory is here. Whether it was waiting for it.
    pub fn loaded(&mut self) -> bool {
        let was_waiting = self.step == Step::Load;
        if was_waiting {
            self.step = Step::Nothing;
        }
        was_waiting
    }

    /// Takes the stacking tile where it has to be, at the height of the next furni.
    fn raise(&mut self, tile: &Furni, at: Tile, direction: Direction) {
        let (Some(job), Some(now)) = (self.line.front_mut(), Spot::of(tile)) else { return };
        let height = job.fixed.unwrap_or_else(|| rounded(top_of(job.area())));
        job.height = height;
        let borrowed = self.borrowed.get_or_insert(Borrowed { id: tile.id, home: Some(now), asked: now });
        let there = Spot { tile: at, direction, height };
        borrowed.go(there);
        self.step = Step::Move(there);
        self.look_at(tile);
    }

    /// Places the furni when the stacking tile is ready.
    fn look_at(&mut self, tile: &Furni) {
        let Step::Move(there) = self.step else { return };
        let is_mine = self.borrowed.as_ref().is_some_and(|borrowed| borrowed.id == tile.id);
        if !is_mine || !Spot::of(tile).is_some_and(|now| now.is_near(there)) {
            return;
        }
        let Some(job) = self.line.front() else { return };
        self.step = Step::Place;
        if job.is_lent {
            Inventory.place_lent_at(&job.class.code, job.tile, job.look);
        } else if let Some(furni) = Inventory.find(&job.class.code) {
            furni.place_looking(job.tile, job.direction());
        }
    }

    /// Whether the furni that has moved was what it waited for.
    pub fn moved(&mut self, furni: &Furni) -> bool {
        let was_waiting = matches!(self.step, Step::Move(_));
        self.look_at(furni);
        was_waiting && self.step == Step::Place
    }

    /// Whether the furni that has come was what it waited for.
    pub fn added(&mut self, furni: &Furni) -> bool {
        match self.step {
            Step::Bring { code, at } if furni.class.code == code && furni.tile == Some(at) => {
                let Some(now) = Spot::of(furni) else { return false };
                self.borrowed = Some(Borrowed { id: furni.id, home: None, asked: now });
                self.step = Step::Nothing;
            }
            Step::Place if self.line.front().is_some_and(|job| job.is(furni)) => {
                if let Some(job) = self.line.pop_front() {
                    job.ghost.remove();
                }
                self.step = Step::Nothing;
            }
            _ => return false,
        }
        true
    }

    /// Leaves the stacking tile where it was in the room, or aside when it was brought. It stays there for the next time.
    pub fn put_back(&mut self) {
        let Some(tile) = self.borrowed.as_ref().and_then(|borrowed| Furniture.with_id(borrowed.id)) else { return };
        let Some(borrowed) = &mut self.borrowed else { return };
        let aside = || {
            let place = free_place(&tile)?;
            Some(Spot { tile: place, direction: tile.direction, height: Room.floor_height(place).unwrap_or_default() })
        };
        if let Some(home) = borrowed.home.or_else(aside) {
            borrowed.home = Some(home);
            borrowed.go(home);
        }
    }
}

#[cfg(test)]
mod tests;
