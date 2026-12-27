use plugins::prelude::*;

use super::stacker::Area;

/// How much of the ruler one of its pictures is, in pixels of the screen at any zoom.
const STRETCH: i32 = 16;
/// The pictures of a ruler that is too high to draw it whole: what is seen is the part beside the furni.
const MOST_STRETCHES: i32 = 40;
/// What the client leaves under a picture that it puts on a tile.
const GAP: i32 = 4;
/// The pieces of what is left when it is shorter than a picture.
const BIT: i32 = 4;
const FOOT: i32 = 2;
const HALF_MARK: i32 = 4;
const HALF_LABEL: i32 = 9;
const HALF_TEXT: i32 = 8;
const BESIDE: i32 = 28;
const GOLD: Color = Color::rgb(255, 211, 107);

/// How many pixels a tile of height measures now, downwards. A room seen as in a mirror is upside down.
fn tile_in_pixels() -> i32 {
    let pixels = match Camera.zoom() {
        Zoom::Half => 16,
        Zoom::Double => 64,
        Zoom::Four => 128,
        Zoom::Eight => 256,
        Zoom::Sixteen => 512,
        _ => 32,
    };
    if Camera.is_mirrored() { -pixels } else { pixels }
}

fn pixels(height: f32, tile: i32) -> i32 {
    (height * tile as f32).round() as i32
}

/// A ruler that stands on the floor at the left of some tiles.
struct Ruler {
    corner: Tile,
    floor: f32,
    /// How many pixels a tile of height measures.
    tile: i32,
    /// Where the floor is, from where the client puts what is drawn on the tile.
    ground: i32,
}

impl Ruler {
    fn beside(area: Area) -> Option<Self> {
        let corner = Tile { x: area.from.x, y: area.from.y + area.length - 1 };
        let floor = Room.floor_height(corner)?;
        let tile = tile_in_pixels();
        let ground = pixels(Room.height(corner).unwrap_or(floor) - floor, tile);
        Some(Self { corner, floor, tile, ground })
    }

    fn length(&self, height: f32) -> i32 {
        pixels(height - self.floor, self.tile).abs()
    }

    fn up(&self, length: i32) -> i32 {
        self.ground - length * self.tile.signum()
    }

    /// Puts a picture with its middle at some pixels from the floor.
    fn put(&self, over: &mut Overlay, picture: Image, middle: i32, height: i32) {
        over.tile(self.corner).image(picture).moved(-self.tile, self.up(middle) + height / 2 + GAP);
    }

    fn draw_bar(&self, over: &mut Overlay, height: f32) {
        let whole = self.length(height);
        if whole == 0 {
            return;
        }
        let (stretches, is_upright) = (whole / STRETCH, self.tile > 0);
        let end = if is_upright { image!("ruler_foot.png") } else { image!("ruler_head.png") };
        self.put(over, end, -FOOT / 2, FOOT);
        if stretches > 0 {
            self.put(over, image!("ruler_bar.png"), whole - STRETCH / 2, STRETCH);
        } else {
            for bit in 0..(whole + BIT - 1) / BIT {
                self.put(over, image!("ruler_bit.png"), (bit * BIT).min(whole - BIT) + BIT / 2, BIT);
            }
        }
        for stretch in (stretches - MOST_STRETCHES).max(0)..stretches {
            let is_a_tile = (stretch * STRETCH) % self.tile.abs() == 0;
            let picture = if is_a_tile { image!("ruler_tile.png") } else { image!("ruler.png") };
            self.put(over, picture, stretch * STRETCH + STRETCH / 2, STRETCH);
        }
    }

    /// Marks a height and writes it beside.
    fn mark(&self, over: &mut Overlay, height: f32) {
        let right = -self.tile - BESIDE * self.tile.signum();
        let at = self.up(self.length(height)) + GAP;
        over.tile(self.corner).image(image!("ruler_label.png")).moved(right, at + HALF_LABEL);
        over.tile(self.corner).image(image!("ruler_mark.png")).moved(-self.tile, at + HALF_MARK);
        over.tile(self.corner).text(format!("{height:.2}")).color(GOLD).moved(right, at + HALF_TEXT);
    }
}

/// Draws a ruler from the floor to the height a furni of the room is at.
pub fn measure(over: &mut Overlay, furni: &Furni) {
    let Some(ruler) = Area::standing(furni).and_then(Ruler::beside) else { return };
    ruler.draw_bar(over, furni.height);
    ruler.mark(over, furni.height);
}
