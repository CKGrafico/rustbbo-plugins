mod traits;

use std::ops::RangeInclusive;

use plugins::prelude::*;

pub use traits::{SMALL_STEP, STEP, Trait};

/// The numbers of the selected furni, to write where the player may edit the wired.
#[part]
pub struct FurniInfo {
    #[default(true)]
    is_shown: bool,
    #[skip]
    has_asked: bool,
    /// Whether the hotel has said the variables of the room.
    #[skip]
    is_known: bool,
}

#[events]
impl Events for FurniInfo {
    fn room_entered(&mut self) {
        (self.has_asked, self.is_known) = (false, false);
        if Wired.can_edit() {
            self.ask_variables_once();
        }
    }

    fn wired_variables(&mut self, _: &WiredVariables) {
        self.is_known = true;
    }
}

impl FurniInfo {
    pub fn draw_options(&mut self, ui: &mut Ui) {
        ui.toggle("Position and state of the furni", &mut self.is_shown);
    }

    fn ask_variables_once(&mut self) {
        if !self.has_asked {
            self.has_asked = true;
            Wired.ask_variables();
        }
    }
}

#[actions]
impl FurniInfo {
    #[panel(Panel::Furni, "BuildKit", if self.is_shown)]
    fn info(&mut self, ui: &mut Ui, furni: Furni) {
        let can_edit = Wired.can_edit();
        if can_edit {
            self.ask_variables_once();
        }
        let variables = if can_edit { Wired.variables() } else { Vec::new() };
        let is_known = self.is_known || !can_edit || !variables.is_empty();
        ui.grid(2, |ui| {
            for part in Trait::ALL {
                let variable = part.variable(&variables).filter(|_| can_edit);
                ui.id((furni.id, part.label()), |ui| draw_trait(ui, &furni, part, (variable, is_known)));
            }
        });
    }
}

fn draw_trait(ui: &mut Ui, furni: &Furni, part: Trait, (variable, is_known): (Option<&str>, bool)) {
    ui.row(|ui| {
        ui.image(part.icon()).tip(part.label());
        match variable.zip(part.range()) {
            Some((variable, range)) => draw_number(ui, furni, part, (variable, range)),
            None if !is_known && let Some(range) = part.range() => {
                ui.enabled(false, |ui| _ = ui.number("", &mut part.number(furni), range).decimals(part.decimals()).step(1.0).tip(part.label()));
            }
            None if part == Trait::Id => {
                if ui.link(part.text(furni)).tip("Copy the ID").clicked() {
                    Clipboard.write(part.text(furni));
                    Notifications.show("ID copied");
                }
            }
            None => _ = ui.text(part.text(furni)),
        }
    });
}

fn draw_number(ui: &mut Ui, furni: &Furni, part: Trait, (variable, range): (&str, RangeInclusive<f64>)) {
    let mut number = part.number(furni);
    let field = ui.number("", &mut number, range).decimals(part.decimals()).step(part.step(furni));
    let is_written = field.tip(part.label()).changed();
    if is_written && let Some(value) = part.written(furni, number) {
        furni.set_wired_value(variable, value);
    }
}

#[cfg(test)]
mod tests;
