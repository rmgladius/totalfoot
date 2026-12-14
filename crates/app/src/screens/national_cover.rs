//! Not in the original: a player of the human's national team who was injured is back. The
//! one called up over the limit for him stays or goes; when he stays and the squad passes the
//! limit, the coach picks who leaves.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::PlayerId;
use brasfoot_simulation::national_teams::{self, SQUAD_MAX};
use eframe::egui::{self, Stroke, vec2};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::national_call::{self, RowNotes};
use crate::screens::{controls, widgets};
use crate::{glyphs, motion, theme};

/// Whether the coach chose to keep the cover and now picks who leaves.
#[derive(Default)]
pub struct NationalCoverState {
    pub picking: bool,
}

pub fn window(s: &mut CareerScreen, state: &mut NationalCoverState, ctx: &egui::Context, t: &Translator, files: &GameFiles) {
    let Some((team, injured, cover)) = s.career.national_cover_back() else { return };
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let (mut keep, mut release, mut leaving): (bool, bool, Option<PlayerId>) = (false, false, None);
    let mut open = true;
    let size = if state.picking { vec2(620.0, 620.0) } else { vec2(560.0, 170.0) };
    motion::dialog(ctx, "national-cover", &mut open, size, frame, |ui, _| {
        let world = &s.career.world;
        let (injured_name, cover_name) = (world.player(injured).name.clone(), world.player(cover).name.clone());
        // the answer cannot wait: no close button
        ui.horizontal(|ui| {
            widgets::icon_glyph(ui, glyphs::USERS, 24.0, theme::ACCENT);
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t.text("national-cover-title", None)).font(theme::bold(18.0)).color(theme::TEXT));
        });
        ui.add_space(10.0);
        let a = args([("injured", injured_name), ("cover", cover_name.clone())]);
        ui.label(egui::RichText::new(t.text("national-cover-text", Some(&a))).font(theme::regular(13.0)).color(theme::MUTED));
        ui.add_space(12.0);
        if !state.picking {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if controls::button(ui, &t.text("national-cover-keep", Some(&args([("name", cover_name.clone())]))), controls::Kind::Primary, true).clicked() {
                    keep = true;
                }
                ui.add_space(8.0);
                if controls::button(ui, &t.text("national-cover-release", Some(&args([("name", cover_name)]))), controls::Kind::Secondary, true).clicked() {
                    release = true;
                }
            });
            return;
        }
        // keeping him passes the limit: someone of the squad leaves
        let a = args([("count", world.club(team).squad.len()), ("max", SQUAD_MAX)]);
        ui.label(egui::RichText::new(t.text("national-cover-pick", Some(&a))).font(theme::bold(13.0)).color(theme::STAR));
        ui.add_space(8.0);
        let mut listed: Vec<(PlayerId, i32)> = world.club(team).squad.iter().map(|&p| (p, brasfoot_engine::tactics::best_value(world, p))).collect();
        listed.sort_by(|a, b| world.player(a.0).position.cmp(&world.player(b.0).position).then(b.1.cmp(&a.1)));
        let tip = t.text("national-call-drop", None);
        // the squad in a block of its own; the button keeps its room below
        let room = ui.available_height() - 50.0;
        crate::screens::modkit::framed(ui, None, |ui| {
            national_call::header_over(ui, t, crate::screens::modkit::lane(ui, listed.len(), 30.0, room - 40.0));
            ui.add_space(2.0);
            egui::ScrollArea::vertical().id_salt("national-cover-squad").max_height(room - 40.0).auto_shrink([false, false]).show(ui, |ui| {
                for (i, &(p, strength)) in listed.iter().enumerate() {
                    let notes: RowNotes = national_call::notes_for(t, s, team, p);
                    if national_call::row(ui, t, files, world, p, strength, i, glyphs::DROP_PLAYER, theme::TEXT_RED, true, &tip, &notes) {
                        leaving = Some(p);
                    }
                }
            });
        });
        ui.add_space(8.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("national-cover-back", None), controls::Kind::Secondary, true).clicked() {
                state.picking = false;
            }
        });
    });
    if release {
        s.career.answer_national_cover(injured, false, None);
        state.picking = false;
    } else if keep {
        if national_teams::keeping_needs_a_drop(&s.career.world, team, injured) {
            state.picking = true;
        } else {
            s.career.answer_national_cover(injured, true, None);
        }
    } else if let Some(p) = leaving {
        s.career.answer_national_cover(injured, true, Some(p));
        state.picking = false;
    }
}
