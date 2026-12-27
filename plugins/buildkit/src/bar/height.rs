use plugins::prelude::*;

use crate::furni::{SMALL_STEP, STEP, Trait};

const MOST_EXPECTED: usize = 20;
const LAST: f64 = 80.0;

/// A furni the player has just left somewhere, until the hotel says it is there.
#[derive(Debug, Clone, PartialEq)]
enum Expected {
    Placed { class: String, tile: Tile },
    Moved(FurniId),
}

/// The height that everything the player places or moves gets while it is fixed.
#[saved]
pub struct FixedHeight {
    #[default(1.0)]
    height: f64,
    #[skip]
    is_fixed: bool,
    /// Whether a stacking tile gives it, so that the wired are not needed.
    #[skip]
    has_stacking_tile: bool,
    #[skip]
    expected: Vec<Expected>,
}

impl FixedHeight {
    pub fn free(&mut self) {
        if std::mem::take(&mut self.is_fixed) {
            Furniture.carry_at(None);
        }
        self.expected.clear();
    }

    fn can_be_fixed(&self) -> bool {
        self.has_stacking_tile || Wired.can_edit()
    }

    pub fn use_stacking_tile(&mut self, has_it: bool) {
        self.has_stacking_tile = has_it;
        if self.is_fixed && !self.can_be_fixed() {
            self.free();
        }
    }

    /// Fixes the height, beginning with the one of the selected furni or the last one, or frees it.
    pub fn turn(&mut self) {
        if self.is_fixed {
            self.free();
        } else if self.can_be_fixed() {
            let selected = Furniture.selected().filter(|furni| furni.tile.is_some());
            self.is_fixed = true;
            self.set(selected.map_or(self.height, |furni| Trait::Height.number(&furni)));
        }
    }

    pub fn draw_button(&mut self, ui: &mut Ui) {
        if !self.can_be_fixed() {
            return;
        }
        let icon = if self.is_fixed { image!("z_fixed.png") } else { image!("z.png") };
        if ui.image(icon).tip("Fixed height").clicked() {
            self.turn();
        }
    }

    /// The field to write it, while it is fixed.
    pub fn draw_field(&mut self, ui: &mut Ui) {
        if self.is_fixed {
            let mut height = self.height;
            let step = if Modifier::Shift.is_held() { SMALL_STEP } else { STEP };
            if ui.number("", &mut height, 0.0..=LAST).decimals(2).step(step).tip("Height").changed() {
                self.set(height);
            }
        }
    }

    pub fn raise(&mut self) {
        self.add(STEP);
    }

    pub fn lower(&mut self) {
        self.add(-STEP);
    }

    fn set(&mut self, height: f64) {
        self.height = height.clamp(0.0, LAST);
        Furniture.carry_at(Some(self.height as f32));
    }

    fn add(&mut self, more: f64) {
        self.set(((self.height + more) * 100.0).round() / 100.0);
    }

    /// The height, while it is fixed.
    pub fn fixed(&self) -> Option<f64> {
        (self.is_fixed && self.can_be_fixed()).then_some(self.height)
    }

    fn expect(&mut self, expected: Expected) {
        if self.fixed().is_some() {
            self.expected.truncate(MOST_EXPECTED - 1);
            self.expected.insert(0, expected);
        }
    }

    pub fn placing(&mut self, place: &PlaceFurni) {
        if let Some((class, tile)) = place.class.as_ref().zip(place.tile) {
            self.expect(Expected::Placed { class: class.code.clone(), tile });
        }
    }

    pub fn moving(&mut self, moved: &MoveFurni) {
        self.expect(Expected::Moved(moved.furni.id));
    }

    pub fn placed(&mut self, furni: &Furni) {
        if let Some(tile) = furni.tile {
            self.arrived(&Expected::Placed { class: furni.class.code.clone(), tile }, furni);
        }
    }

    pub fn moved(&mut self, furni: &Furni) {
        self.arrived(&Expected::Moved(furni.id), furni);
    }

    fn arrived(&mut self, what: &Expected, furni: &Furni) {
        let Some(at) = self.expected.iter().position(|expected| expected == what) else { return };
        self.expected.remove(at);
        let Some(height) = self.fixed().filter(|_| Wired.can_edit()) else { return };
        if let Some((variable, value)) = Trait::Height.variable(&[]).zip(Trait::Height.written(furni, height)) {
            furni.set_wired_value(variable, value);
        }
    }
}
