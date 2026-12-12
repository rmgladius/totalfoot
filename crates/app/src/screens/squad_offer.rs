//! The game's offer screen (`a.jm`, "Oferta de compra" / "Proposta de empréstimo") for the
//! offers and loan requests the mod's windows make for the human squad
//! (`Mercado.mostrarPropostas`), one after another. Selling or lending rebuilds the main screen,
//! which runs the mod's clock again (`best.S.aY(2)`).

use brasfoot_i18n::{Translator, args};
use eframe::egui;

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{form, widgets};

use crate::{format, glyphs, motion, theme};

/// The first offer still waiting, if any, as a dialog.
pub fn window(s: &mut CareerScreen, ctx: &egui::Context, t: &Translator, files: &GameFiles) {
    // Mercado.mostrar: an offer for a player no longer at a human club is not shown
    while let Some(&offer) = s.career.systems.squad_offers.first() {
        let shown = s.career.world.player(offer.player).club.is_some_and(|c| brasfoot_systems::economy::is_human(&s.career.world, c));
        if shown {
            break;
        }
        s.career.systems.squad_offers.remove(0);
    }
    let Some(&offer) = s.career.systems.squad_offers.first() else { return };
    let mut open = true;
    let mut answer = None;
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(egui::Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    motion::dialog(ctx, "squad-offer", &mut open, egui::vec2(560.0, 470.0), frame, |ui, open| {
        let title = if offer.loan { "squad-offer-title-loan" } else { "squad-offer-title-sale" };
        if widgets::dialog_title(ui, files, Some(glyphs::MARKET), &t.text(title, None)) {
            *open = false;
        }
        let world = &s.career.world;
        let x = world.player(offer.player);
        // not in the original: the buyer and the offer against the player's value, then the
        // player as the squad sees him
        egui::Frame::new().fill(theme::CARD).corner_radius(10).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                widgets::crest(ui, files, world, offer.buyer, 40.0);
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let club = world.club(offer.buyer);
                    let what = if offer.loan { t.text("squad-offer-wants-loan", Some(&args([("club", club.name.clone())]))) } else { t.text("squad-offer-offers", Some(&args([("club", club.name.clone())]))) };
                    ui.label(egui::RichText::new(what).font(theme::regular(12.5)).color(theme::MUTED));
                    let amount = if offer.value > 0 { format::money(t, offer.value).trim_end().to_owned() } else { t.text("squad-offer-no-fee", None) };
                    ui.label(egui::RichText::new(amount).font(theme::bold(20.0)).color(egui::Color32::WHITE));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !offer.loan && x.market_value > 0 && offer.value > 0 {
                        let share = (offer.value as f64 / x.market_value as f64 - 1.0) * 100.0;
                        let (key, color) = if share >= 0.5 { ("squad-offer-above", theme::GOOD) } else if share <= -0.5 { ("squad-offer-below", theme::BAD) } else { ("squad-offer-even", theme::TEXT) };
                        let text = t.text(key, Some(&args([("percent", share.abs().round() as i64)])));
                        chip(ui, &text, color);
                    }
                });
            });
        });
        ui.add_space(8.0);
        // whether he was for sale, and at what price
        if !offer.loan {
            let (text, color) = if x.listed_for_sale {
                (t.text("squad-offer-listed", Some(&args([("price", format::money(t, x.price as i64).trim_end().to_owned())]))), theme::TEXT_BLUE)
            } else {
                (t.text("squad-offer-not-listed", None), theme::WARN)
            };
            ui.label(egui::RichText::new(text).font(theme::bold(13.0)).color(color));
            ui.add_space(6.0);
        }
        player_sheet(ui, t, files, world, &s.career.runtime.clock, offer.player);
        ui.add_space(12.0);
        let main = if offer.loan { "squad-offer-button-accept" } else { "squad-offer-button-sell" };
        let (refuse, accept) = form::footer(ui, &t.text("squad-offer-button-refuse", None), &t.text(main, None));
        if refuse {
            answer = Some(false);
        }
        if accept {
            answer = Some(true);
        }
    });
    if !open && answer.is_none() {
        answer = Some(false);
    }
    if let Some(accept) = answer {
        s.career.systems.squad_offers.remove(0);
        s.career.answer_squad_offer(offer, accept);
    }
}

/// A small rounded label.
fn chip(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    egui::Frame::new().fill(color.gamma_multiply(0.18)).corner_radius(10).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
        ui.label(egui::RichText::new(text).font(theme::bold(12.0)).color(color));
    });
}

/// Not in the original: the player under offer as the squad sees him: his card, his place in
/// the team and his season, his strength and overall, his energy, contract and money.
fn player_sheet(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &brasfoot_model::world::World, clock: &brasfoot_model::clock::Clock, p: brasfoot_model::ids::PlayerId) {
    let x = world.player(p);
    egui::Frame::new().fill(theme::CARD).corner_radius(10).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            widgets::flag(ui, files, x.country, 22.0);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&x.name).font(theme::bold(17.0)).color(egui::Color32::WHITE));
                    let star = x.star_level();
                    if star != brasfoot_model::player::StarLevel::None {
                        widgets::icon_glyph(ui, glyphs::STAR, 14.0, widgets::star_color(star));
                    }
                });
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 18.0), egui::Sense::hover());
                    widgets::paint_position_badge(ui.painter(), t, rect.center(), x.position);
                    ui.add_space(2.0);
                    let age = t.text("teams-player-age", Some(&args([("age", x.age.to_string())])));
                    ui.label(egui::RichText::new(age).font(theme::regular(12.0)).color(theme::MUTED));
                    let (role, color) = if brasfoot_engine::tactics::is_starter(world, p) { (t.text("squad-offer-starter", None), theme::GOOD) } else { (t.text("squad-offer-reserve", None), theme::MUTED) };
                    chip(ui, &role, color);
                    // not in the original: a kid of the club's own academy, and one still of youth age
                    let own = x.club.map(|c| world.club(c).id);
                    if world.mods.academy_graduates.iter().any(|g| g.player == p && Some(g.club) == own) {
                        chip(ui, &t.text("squad-offer-graduate", None), crate::screens::modkit::GOLD);
                    }
                    if x.age < 20 {
                        chip(ui, &t.text("squad-offer-under-20", None), theme::TEXT_BLUE);
                    }
                });
            });
        });
        ui.add_space(10.0);
        let (assists, goals, games) = x.season_totals(world.season());
        let overall = brasfoot_engine::tactics::best_value(world, p) + brasfoot_engine::stars::squad_bonus(world, p);
        let average = x.season_average_rating().map_or_else(|| "--".to_owned(), |r| format::rating(t, r));
        let tiles = [
            (t.text("squad-offer-overall", None), overall.to_string(), theme::rating_color(overall)),
            (t.text("squad-offer-strength", None), x.strength.to_string(), theme::TEXT),
            (t.text("squad-offer-games", None), games.to_string(), theme::TEXT),
            (t.text("squad-offer-goals", None), goals.to_string(), theme::TEXT),
            (t.text("squad-offer-assists", None), assists.to_string(), theme::TEXT),
            (t.text("squad-offer-average", None), average, theme::TEXT),
        ];
        ui.columns(6, |cols| {
            for (i, (label, value, color)) in tiles.into_iter().enumerate() {
                egui::Frame::new().fill(theme::PANEL).corner_radius(8).inner_margin(egui::Margin::symmetric(4, 6)).show(&mut cols[i], |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(value).font(theme::bold(16.0)).color(color));
                        ui.label(egui::RichText::new(label).font(theme::regular(10.5)).color(theme::MUTED));
                    });
                });
            }
        });
        ui.add_space(10.0);
        let contract = format::date_medium(t, clock, x.contract_until);
        let rows = [
            (glyphs::CASH, t.text("squad-offer-value", None), format::money(t, x.market_value as i64).trim_end().to_owned()),
            (glyphs::CONTRACT, t.text("squad-offer-salary", None), format::money(t, x.salary as i64).trim_end().to_owned()),
            (glyphs::CALENDAR, t.text("squad-offer-contract", None), contract),
            (glyphs::SOCCER_BALL, t.text("squad-offer-career-goals", None), x.career_goals.to_string()),
        ];
        for (icon, label, value) in rows {
            ui.horizontal(|ui| {
                ui.set_min_height(22.0);
                widgets::icon_glyph(ui, icon, 13.0, theme::MUTED);
                ui.add_space(2.0);
                ui.label(egui::RichText::new(label).font(theme::regular(12.5)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(value).font(theme::bold(12.5)));
                });
            });
        }
        ui.horizontal(|ui| {
            ui.set_min_height(22.0);
            widgets::icon_glyph(ui, glyphs::HEART, 13.0, theme::MUTED);
            ui.add_space(2.0);
            ui.label(egui::RichText::new(t.text("squad-offer-energy", None)).font(theme::regular(12.5)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(egui::vec2(132.0, 16.0), egui::Sense::hover());
                widgets::paint_energy_bar(ui.painter(), rect, x.fitness);
            });
        });
    });
}
