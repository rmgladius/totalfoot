//! Not in the original: before the first match of a tournament the coach of a national team
//! confirms the squad he takes to it. He may go and change it first; the match waits.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::PlayerId;
use brasfoot_simulation::national_job;
use eframe::egui::{self, Stroke, vec2};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::national_call::NationalCallState;
use crate::screens::{controls, new_game, widgets};
use crate::{glyphs, motion, theme};

/// The federation's target as a sentence: the knockout round to reach, the place in a table,
/// or none.
pub fn target_text(t: &Translator, target: i32, league: bool) -> String {
    if league {
        return t.text("national-target-place", Some(&args([("place", target)])));
    }
    match target {
        1 | 2 | 4 | 8 | 16 => t.text(&format!("national-target-{target}"), None),
        _ => t.text("national-target-none", None),
    }
}

/// Why the squad cannot change now: the tournament that locks it.
pub fn locked_text(t: &Translator, world: &brasfoot_model::world::World, c: brasfoot_model::ids::CompetitionId) -> String {
    let key = if national_job::short_tournament(world, c) { "national-call-locked" } else { "national-call-locked-day" };
    t.text(key, Some(&args([("competition", widgets::competition_name(t, world, c))])))
}

pub fn window(s: &mut CareerScreen, ctx: &egui::Context, t: &Translator, _files: &GameFiles) {
    let Some((team, c, m)) = s.career.national_confirmation() else { return };
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let (mut go, mut change) = (false, false);
    let mut open = true;
    motion::dialog(ctx, "national-confirm", &mut open, vec2(660.0, 640.0), frame, |ui, _| {
        let world = &s.career.world;
        let name = new_game::country_name(t, world.club(team).country);
        let competition = widgets::competition_name(t, world, c);
        let g = world.game_match(m);
        let rival = if g.home == Some(team) { g.away } else { g.home };
        let rival = rival.map(|r| widgets::club_name(t, world, r)).unwrap_or_default();
        // the answer cannot wait: no close button
        ui.horizontal(|ui| {
            widgets::icon_glyph(ui, glyphs::TROPHY, 24.0, theme::STAR);
            ui.add_space(6.0);
            ui.label(egui::RichText::new(t.text("national-confirm-title", Some(&args([("competition", competition.clone())])))).font(theme::bold(18.0)).color(theme::TEXT));
        });
        ui.add_space(10.0);
        let key = if national_job::short_tournament(world, c) { "national-confirm-short" } else { "national-confirm-qualifiers" };
        let a = args([("team", name.clone()), ("rival", rival)]);
        ui.label(egui::RichText::new(t.text(key, Some(&a))).font(theme::regular(13.0)).color(theme::MUTED));
        if let Some((target, league)) = national_job::target_today(world, team) {
            ui.add_space(6.0);
            let a = args([("target", target_text(t, target, league))]);
            ui.label(egui::RichText::new(t.text("national-confirm-target", Some(&a))).font(theme::bold(13.0)).color(theme::STAR));
        }
        ui.add_space(12.0);
        // the squad by position, the strongest first, in two columns
        let mut listed: Vec<(PlayerId, i32)> = world.club(team).squad.iter().map(|&p| (p, brasfoot_engine::tactics::best_value(world, p))).collect();
        listed.sort_by(|a, b| world.player(a.0).position.cmp(&world.player(b.0).position).then(b.1.cmp(&a.1)));
        let a = args([("count", listed.len())]);
        ui.label(egui::RichText::new(t.text("national-confirm-squad", Some(&a))).font(theme::bold(14.0)).color(theme::TEXT));
        ui.add_space(6.0);
        let today = world.today_millis();
        let half = listed.len().div_ceil(2);
        egui::ScrollArea::vertical().id_salt("national-confirm-squad").max_height(ui.available_height() - 56.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.columns(2, |cols| {
                for (col, chunk) in cols.iter_mut().zip(listed.chunks(half.max(1))) {
                    for &(p, strength) in chunk {
                        let x = world.player(p);
                        col.horizontal(|ui| {
                            ui.add_sized(vec2(18.0, 20.0), egui::Label::new(egui::RichText::new(widgets::position_short(t, x.position)).font(theme::bold(12.0)).color(theme::MUTED)));
                            ui.add_sized(vec2(26.0, 20.0), egui::Label::new(egui::RichText::new(strength.to_string()).font(theme::bold(12.0)).color(theme::ACCENT)));
                            let color = if x.is_injured(today) { theme::TEXT_RED } else { theme::TEXT };
                            let label = ui.label(egui::RichText::new(&x.name).font(theme::regular(12.0)).color(color));
                            if x.is_injured(today) {
                                label.on_hover_text(t.text("national-confirm-injured", None));
                            }
                        });
                    }
                }
            });
        });
        ui.add_space(10.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("national-confirm-go", Some(&args([("count", listed.len())]))), controls::Kind::Primary, true).clicked() {
                go = true;
            }
            ui.add_space(8.0);
            if controls::button(ui, &t.text("national-confirm-change", None), controls::Kind::Secondary, true).clicked() {
                change = true;
            }
        });
    });
    if go && s.career.confirm_national_squad() {
        s.national_confirm_later = false;
        s.status = Some((t.text("national-confirm-done", None), theme::GOOD));
    } else if change {
        s.national_confirm_later = true;
        s.national_call = Some(NationalCallState::new(team));
        s.status = Some((t.text("national-confirm-later", None), theme::WARN));
    }
}
