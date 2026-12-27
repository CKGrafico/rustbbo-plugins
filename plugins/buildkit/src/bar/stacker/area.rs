use plugins::prelude::*;

/// Some tiles of the room in a rectangle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Area {
    pub from: Tile,
    pub width: i32,
    pub length: i32,
}

impl Area {
    /// What a furni takes when it stands on a tile looking somewhere.
    pub fn of(class: &FurniClass, from: Tile, direction: Direction) -> Self {
        let (width, length) = (i32::from(class.width.max(1)), i32::from(class.length.max(1)));
        let is_turned = matches!(direction, Direction::East | Direction::West);
        let (width, length) = if is_turned { (length, width) } else { (width, length) };
        Self { from, width, length }
    }

    pub fn standing(furni: &Furni) -> Option<Self> {
        furni.tile.map(|tile| Self::of(&furni.class, tile, furni.direction))
    }

    pub fn tiles(self) -> impl Iterator<Item = Tile> {
        let Self { from, width, length } = self;
        (0..length).flat_map(move |y| (0..width).map(move |x| Tile { x: from.x + x, y: from.y + y }))
    }

    pub fn meets(self, other: Self) -> bool {
        let apart = |a: i32, wide: i32, b: i32, other: i32| a + wide <= b || b + other <= a;
        !apart(self.from.x, self.width, other.from.x, other.width) && !apart(self.from.y, self.length, other.from.y, other.length)
    }

    /// Where to leave something of this size so that it covers the area and all of it is on the floor.
    pub fn covered_by(self, width: i32, length: i32, is_floor: impl Fn(Tile) -> bool) -> Option<Self> {
        let (more_x, more_y) = (width - self.width, length - self.length);
        if more_x < 0 || more_y < 0 {
            return None;
        }
        let mut places = (0..=more_y).flat_map(|y| (0..=more_x).map(move |x| (x, y)));
        places.find_map(|(x, y)| {
            let place = Self { from: Tile { x: self.from.x - x, y: self.from.y - y }, width, length };
            place.tiles().all(&is_floor).then_some(place)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: i32, y: i32, width: i32, length: i32) -> Area {
        Area { from: Tile { x, y }, width, length }
    }

    #[test]
    fn a_turned_furni_takes_other_tiles() {
        let bed = FurniClass { width: 2, length: 3, ..FurniClass::default() };
        assert_eq!(Area::of(&bed, (4, 5).into(), Direction::South), area(4, 5, 2, 3));
        assert_eq!(Area::of(&bed, (4, 5).into(), Direction::East), area(4, 5, 3, 2));
    }

    #[test]
    fn areas_that_only_touch_do_not_meet() {
        assert!(area(2, 2, 2, 2).meets(area(3, 3, 1, 1)));
        assert!(!area(2, 2, 2, 2).meets(area(4, 2, 1, 1)));
    }

    #[test]
    fn a_larger_tile_is_moved_until_all_of_it_is_on_the_floor() {
        let is_floor = |tile: Tile| (0..6).contains(&tile.x) && (0..6).contains(&tile.y);
        assert_eq!(area(1, 1, 1, 1).covered_by(2, 2, is_floor), Some(area(1, 1, 2, 2)));
        assert_eq!(area(5, 5, 1, 1).covered_by(2, 2, is_floor), Some(area(4, 4, 2, 2)));
        assert_eq!(area(1, 1, 3, 1).covered_by(2, 2, is_floor), None);
        assert_eq!(area(1, 1, 3, 1).covered_by(8, 8, is_floor), None);
    }
}
