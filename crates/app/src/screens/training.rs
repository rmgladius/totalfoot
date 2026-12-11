//! The training (`a.iQ`, "Treino"): the club's weekly focus, main or secondary skills
//! (`ah.bZ(int)`), and whether the assistant coach picks it each week (`ah.M(boolean)`). Both are
//! written at once, the original has no save button. Not in the original: the training load
//! (light, moderate or heavy), which the assistant also picks when he decides, and which is
//! there with the classic strength too (the focus only with individual skills).

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::ClubId;
use brasfoot_model::mods::TrainingLoad;
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::glyphs;
use crate::screens::career::CareerScreen;
use crate::screens::{controls, menu, widgets};
use crate::{motion, theme};

/// The window opens for the human's club; the focus shows only with individual skills.
pub fn available(_world: &brasfoot_model::world::World, club: Option<ClubId>) -> bool {
    club.is_some()
}

const LOADS: [TrainingLoad; 3] = [TrainingLoad::Light, TrainingLoad::Moderate, TrainingLoad::Heavy];

fn load_key(load: TrainingLoad) -> &'static str {
    match load {
        TrainingLoad::Light => "light",
        TrainingLoad::Moderate => "moderate",
        TrainingLoad::Heavy => "heavy",
    }
}

fn load_color(load: TrainingLoad) -> egui::Color32 {
    match load {
        TrainingLoad::Light => theme::GOOD,
        TrainingLoad::Moderate => theme::ACCENT,
        TrainingLoad::Heavy => theme::STAR,
    }
}

pub fn window(s: &mut CareerScreen, club: ClubId, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let individual = s.career.world.game.individual_skills;
    let height = if individual { 470.0 } else { 360.0 };
    motion::dialog(ctx, "training", open, egui::vec2(520.0, height), frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::TRAINING), &t.text("training-title", None)) {
            *open = false;
        }
        let world = &mut s.career.world;
        let auto = world.club(club).auto_training;
        // the load: the pick, and the week's
        menu::field_label(ui, &t.text("training-label-load", None));
        ui.add_space(4.0);
        let choices = LOADS.map(|l| t.text(&format!("training-load-{}", load_key(l)), None));
        let picked = LOADS.iter().position(|&l| l == world.mods.training_load).unwrap_or(1);
        if let Some(i) = controls::segmented(ui, &choices, picked) {
            world.mods.training_load = LOADS[i];
            if !world.club(club).auto_training {
                world.mods.training_week_load = LOADS[i];
            }
        }
        ui.add_space(6.0);
        let shown = world.mods.training_load;
        ui.label(egui::RichText::new(t.text(&format!("training-load-{}-terms", load_key(shown)), None)).font(theme::regular(12.0)).color(theme::MUTED));
        ui.add_space(10.0);
        let week = world.mods.training_week_load;
        menu::panel().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                widgets::icon_glyph(ui, glyphs::TRAINING, 16.0, load_color(week));
                ui.add_space(4.0);
                let who = if auto { t.text("training-week-assistant", None) } else { t.text("training-week-yours", None) };
                let a = args([("load", t.text(&format!("training-load-{}", load_key(week)), None)), ("who", who)]);
                ui.label(egui::RichText::new(t.text("training-week", Some(&a))).font(theme::bold(13.0)));
            });
        });
        if individual {
            ui.add_space(14.0);
            let c = world.club_mut(club);
            menu::field_label(ui, &t.text("training-label-focus", None));
            ui.add_space(4.0);
            // iQ.sI(): the radio picked is the focus
            if menu::radio(ui, c.training_mode == 0, &t.text("training-radio-main", None), Some(&t.text("training-hint-main", None))) {
                c.training_mode = 0;
            }
            ui.add_space(4.0);
            if menu::radio(ui, c.training_mode != 0, &t.text("training-radio-secondary", None), Some(&t.text("training-hint-secondary", None))) {
                c.training_mode = 1;
            }
        }
        ui.add_space(14.0);
        let mut on = auto;
        if menu::check_row(ui, &mut on, &t.text("training-checkbox-assistant", None), true) {
            world.club_mut(club).auto_training = on;
            world.mods.training_week_load = if on { brasfoot_simulation::training::assistant_load(world, club) } else { world.mods.training_load };
        }
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(26.0);
            ui.label(egui::RichText::new(t.text("training-assistant-hint", None)).font(theme::regular(12.0)).color(theme::MUTED));
        });
    });
}
