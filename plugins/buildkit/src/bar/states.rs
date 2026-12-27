use plugins::prelude::*;

use super::pages::Entry;
use crate::furni::Trait;

const MOST_EXPECTED: usize = 20;

/// Gives the furni of the bar the state of their slot once the hotel has placed them.
#[derive(Debug, Default)]
pub struct States {
    /// What goes with the pointer, and its state.
    carried: Option<(String, i32)>,
    expected: Vec<(String, Tile, i32)>,
}

impl States {
    pub fn carry(&mut self, entry: &Entry) {
        self.carried = entry.look.state.filter(|_| Wired.can_edit()).map(|state| (entry.class.clone(), state));
    }

    pub fn placing(&mut self, place: &PlaceFurni) {
        let Some((class, tile)) = place.class.as_ref().zip(place.tile) else { return };
        if let Some((carried, state)) = &self.carried
            && *carried == class.code
        {
            self.expected.truncate(MOST_EXPECTED - 1);
            self.expected.insert(0, (class.code.clone(), tile, *state));
        }
    }

    pub fn placed(&mut self, furni: &Furni) {
        let is_it = |(class, tile, _): &(String, Tile, i32)| *class == furni.class.code && Some(*tile) == furni.tile;
        let Some(at) = self.expected.iter().position(is_it) else { return };
        let (_, _, state) = self.expected.remove(at);
        let known = Wired.variables();
        if let Some((variable, value)) = Trait::State.variable(&known).zip(Trait::State.written(furni, f64::from(state))) {
            furni.set_wired_value(variable, value);
        }
    }

    pub fn forget(&mut self) {
        *self = Self::default();
    }
}
