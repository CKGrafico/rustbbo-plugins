use std::collections::HashSet;

use plugins::prelude::*;

use super::area::Area;

/// Which stacking tile is used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Choice)]
pub enum Source {
    /// The first there is: in the room, yours, or of the Builders Club.
    #[default]
    Any,
    /// Only yours.
    Mine,
    /// Only the ones of the Builders Club.
    BuildersClub,
}

const NEAR: f32 = 0.011;

struct Kind {
    code: &'static str,
    width: i32,
    length: i32,
}

const fn kind(code: &'static str, width: i32, length: i32) -> Kind {
    Kind { code, width, length }
}

/// From the smallest to the largest.
const KINDS: [Kind; 6] = [
    kind("tile_stackmagic", 1, 1),
    kind("tile_stackmagic1", 2, 1),
    kind("tile_stackmagic2", 2, 2),
    kind("tile_stackmagic4x4", 4, 4),
    kind("tile_stackmagic6x6", 6, 6),
    kind("tile_stackmagic8x8", 8, 8),
];

pub fn is_stacking(class: &FurniClass) -> bool {
    KINDS.iter().any(|kind| kind.code == class.code)
}

/// Where a stacking tile is, and how high.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    pub tile: Tile,
    pub direction: Direction,
    pub height: f32,
}

impl Spot {
    pub fn of(furni: &Furni) -> Option<Self> {
        furni.tile.map(|tile| Self { tile, direction: furni.direction, height: furni.height })
    }

    pub fn is_near(self, other: Self) -> bool {
        self.tile == other.tile && self.direction == other.direction && (self.height - other.height).abs() < NEAR
    }
}

/// The stacking tile in use. It is the same one until the player leaves the room.
#[derive(Debug, Clone, PartialEq)]
pub struct Borrowed {
    pub id: FurniId,
    /// Where it rests. Nothing until one that was brought is set aside.
    pub home: Option<Spot>,
    /// Where the hotel was last asked to leave it. The room says it later.
    pub asked: Spot,
}

impl Borrowed {
    pub fn go(&mut self, to: Spot) {
        if (self.asked.tile, self.asked.direction) != (to.tile, to.direction) {
            Furniture.move_to(self.id, to.tile, to.direction);
        }
        if (self.asked.height - to.height).abs() >= NEAR {
            Furniture.set_stack_height(self.id, to.height);
        }
        self.asked = to;
    }
}

/// Where a stacking tile can come from.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    InTheRoom(Furni),
    Mine(OwnedFurni),
    Lent(&'static str),
}

/// A stacking tile that covers an area, and where it has to be.
#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub found: Found,
    pub code: &'static str,
    pub at: Tile,
    pub direction: Direction,
}

impl Source {
    pub fn takes(self, furni: &Furni) -> bool {
        match self {
            Self::Any => true,
            Self::Mine => !furni.is_lent(),
            Self::BuildersClub => furni.is_lent(),
        }
    }

    fn find(self, code: &'static str) -> Option<Found> {
        let in_the_room = Furniture.of_class(code).into_iter().find(|furni| self.takes(furni)).map(Found::InTheRoom);
        let mine = || Inventory.find(code).filter(|_| self != Self::BuildersClub).map(Found::Mine);
        let lent = || (self != Self::Mine && Inventory.is_lent(code)).then_some(Found::Lent(code));
        in_the_room.or_else(mine).or_else(lent)
    }

    /// The one in use when it covers an area, or the smallest that does.
    pub fn choose(self, area: Area, in_use: Option<&Furni>) -> Option<Pick> {
        let floor: HashSet<Tile> = Room.tiles().into_iter().collect();
        let is_floor = |tile| floor.contains(&tile);
        let fit = |kind: &Kind| {
            let straight = area.covered_by(kind.width, kind.length, is_floor).map(|place| (place.from, Direction::North));
            straight.or_else(|| area.covered_by(kind.length, kind.width, is_floor).map(|place| (place.from, Direction::East)))
        };
        let used = in_use.and_then(|tile| {
            let kind = KINDS.iter().find(|kind| kind.code == tile.class.code)?;
            fit(kind).map(|(at, direction)| Pick { found: Found::InTheRoom(tile.clone()), code: kind.code, at, direction })
        });
        used.or_else(|| {
            KINDS.iter().find_map(|kind| {
                let (at, direction) = fit(kind)?;
                Some(Pick { found: self.find(kind.code)?, code: kind.code, at, direction })
            })
        })
    }
}
