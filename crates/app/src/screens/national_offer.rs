//! The national teams' offer to the human coach (`a.gO` with national teams, `S.a(list, coach,
//! 1)`). The original opens it inside the day; here the day keeps the offer
//! (`mods.national_offer`) and this window answers it on the main screen.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::ClubId;
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{controls, new_game, widgets};
use crate::{glyphs, motion, theme};

pub fn window(s: &mut CareerScreen, ctx: &egui::Context, t: &Translator, files: &GameFiles) {
    let Some(offer) = s.career.world.mods.national_offer.clone() else { return };
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let mut open = true;
    let mut taken: Option<ClubId> = None;
    let mut refused = false;
    let height = 160.0 + offer.teams.len() as f32 * 56.0;
    motion::dialog(ctx, "national-offer", &mut open, egui::vec2(620.0, height.min(700.0)), frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::SHIELD), &t.text("national-offer-title", None)) {
            *open = false;
        }
        let world = &s.career.world;
        let club = s.career.human_club().map(|c| world.club(c).name.clone()).unwrap_or_default();
        let intro = if club.is_empty() { t.text("national-offer-intro-free", None) } else { t.text("national-offer-intro", Some(&args([("club", club)]))) };
        ui.label(egui::RichText::new(intro).font(theme::regular(13.0)).color(theme::MUTED));
        ui.add_space(10.0);
        egui::ScrollArea::vertical().id_salt("national-offer-list").max_height(ui.available_height() - 50.0).auto_shrink([false, true]).show(ui, |ui| {
            for &team in &offer.teams {
                let c = world.club(team);
                egui::Frame::new().fill(theme::HEADER).corner_radius(8).inner_margin(egui::Margin::symmetric(10, 6)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.set_height(30.0);
                        if let Some(uri) = files.national_flag(ui.ctx(), c.country, 26.0) {
                            ui.add(egui::Image::new(uri).texture_options(crate::game_files::FLAG_TEXTURE).fit_to_exact_size(egui::vec2(26.0, 26.0)));
                        }
                        ui.add_space(6.0);
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(new_game::country_name(t, c.country)).font(theme::bold(14.0)));
                            let coach = c.coach.map(|k| world.coach(k).name.clone()).unwrap_or_else(|| "--".to_owned());
                            ui.label(egui::RichText::new(t.text("national-offer-coach", Some(&args([("coach", coach)])))).font(theme::regular(11.0)).color(theme::MUTED));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if controls::compact_button(ui, &t.text("national-offer-accept", None), controls::Kind::Primary, true).clicked() {
                                taken = Some(team);
                            }
                            ui.add_space(12.0);
                            for _ in 0..c.reputation.clamp(0, 5) {
                                widgets::icon_glyph(ui, glyphs::STAR, 13.0, theme::STAR);
                            }
                        });
                    });
                });
                ui.add_space(6.0);
            }
        });
        ui.add_space(6.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("national-offer-refuse", None), controls::Kind::Secondary, true).clicked() {
                *open = false;
            }
        });
    });
    if !open {
        refused = true;
    }
    if let Some(team) = taken {
        let country = s.career.world.club(team).country;
        match s.career.answer_national_offer(Some(team)) {
            Ok(true) => {
                s.status = Some((t.text("national-offer-taken", Some(&args([("team", new_game::country_name(t, country))]))), theme::GOOD));
            }
            Ok(false) => s.status = Some((t.text("national-offer-gone", None), theme::WARN)),
            Err(e) => s.status = Some((e, theme::WARN)),
        }
    } else if refused {
        let _ = s.career.answer_national_offer(None);
    }
}
