//! The mod's proposals that wait for the player's answer: the three master sponsor offers
//! (`Patrocinio.escolher`, "Propostas de patrocínio", closed only by signing one) and an
//! investor's offer to buy the club (`Investidor`, "Proposta de compra do clube"). Both open by
//! themselves on the main screen while the system keeps them waiting.

use brasfoot_i18n::{Translator, args, labels};
use eframe::egui::{self, Color32, vec2};

use crate::game_files::GameFiles;
use crate::glyphs;
use crate::screens::career::CareerScreen;
use crate::screens::widgets;
use crate::screens::modkit::{self, GOLD};
use crate::{format, motion, theme};
use crate::screens::controls;

/// The master sponsor offers, while there are any. Not in the mod's layout: three cards of the
/// same height with the same rows (the bonuses shown as "—" on a fixed offer), each kind with its
/// icon and colour, and what the contract pays for sure and at most.
pub fn master_window(s: &mut CareerScreen, ctx: &egui::Context, t: &Translator, _files: &GameFiles) {
    let offers = s.career.world.mods.master_sponsor.offers.clone();
    let open = !offers.is_empty() && s.career.human_club().is_some();
    if !open {
        return;
    }
    let club = s.career.human_club().map(|c| s.career.world.club(c).name.clone()).unwrap_or_default();
    let mut signed = None;
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(egui::Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(18);
    // no Esc: the original closes only by signing
    let mut keep = true;
    motion::dialog(ctx, "master-offers", &mut keep, vec2(880.0, 470.0), frame, |ui, _| {
        ui.horizontal(|ui| {
            widgets::icon_glyph(ui, glyphs::MEGAPHONE, 20.0, GOLD);
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t.text("proposals-master-heading", None)).font(theme::bold(18.0)).color(Color32::WHITE));
        });
        ui.add_space(2.0);
        modkit::text(ui, &t.text("proposals-master-intro", Some(&args([("club", club.clone())]))), 12.5, theme::MUTED);
        ui.add_space(14.0);
        ui.columns(3, |cols| {
            for (i, k) in offers.iter().enumerate() {
                if offer_card(&mut cols[i], t, k) {
                    signed = Some(i);
                }
            }
        });
    });
    if let Some(i) = signed {
        let career = &mut s.career;
        career.systems.with(&mut career.world, &mut career.runtime, |m| m.sign_master_sponsor(i));
    }
}

/// The icon and colour of an offer's kind.
fn kind_look(kind: brasfoot_model::mods::MasterKind) -> (&'static str, Color32, &'static str) {
    use brasfoot_model::mods::MasterKind::*;
    match kind {
        Fixed => (glyphs::SHIELD, theme::GOOD, "proposals-master-kind-fixed-hint"),
        Mixed => (glyphs::CASH, theme::ACCENT, "proposals-master-kind-mixed-hint"),
        Risky => (glyphs::ALERT, theme::STAR, "proposals-master-kind-risky-hint"),
    }
}

/// One offer; true when signed.
fn offer_card(ui: &mut egui::Ui, t: &Translator, k: &brasfoot_model::mods::MasterContract) -> bool {
    let (icon, color, hint) = kind_look(k.kind);
    let mut sign = false;
    egui::Frame::new().fill(theme::CARD).stroke(egui::Stroke::new(1.0, theme::BORDER)).corner_radius(10).inner_margin(14).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(360.0);
        // the kind: icon, name and what it means
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(30.0, 30.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 15.0, color.gamma_multiply(0.22));
            widgets::paint_icon(ui.painter(), egui::Rect::from_center_size(rect.center(), vec2(15.0, 15.0)), icon, color);
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.label(egui::RichText::new(labels::master_kind(t, k.kind).to_uppercase()).font(theme::bold(12.0)).color(color));
                ui.label(egui::RichText::new(t.text(hint, None)).font(theme::regular(11.0)).color(theme::MUTED));
            });
        });
        ui.add_space(10.0);
        ui.label(egui::RichText::new(brasfoot_model::brands::MASTER_BRANDS[k.brand as usize]).font(theme::bold(17.0)).color(Color32::WHITE));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format::mi(t, k.yearly)).font(theme::bold(22.0)).color(Color32::WHITE));
            ui.label(egui::RichText::new(t.text("proposals-master-per-year", None)).font(theme::regular(12.0)).color(theme::MUTED));
        });
        ui.add_space(8.0);
        line(ui, glyphs::CALENDAR, &t.text("proposals-master-length", None), &t.text("proposals-master-years", Some(&args([("years", k.years as i64)]))), theme::TEXT);
        line(ui, glyphs::LOCK, &t.text("proposals-master-sure", None), &format::mi(t, k.yearly * k.years as i64), theme::TEXT);
        ui.add_space(6.0);
        let rect = ui.available_rect_before_wrap();
        ui.painter().line_segment([egui::pos2(rect.left(), rect.top()), egui::pos2(rect.right(), rect.top())], egui::Stroke::new(1.0, theme::BORDER));
        ui.add_space(8.0);
        ui.label(egui::RichText::new(t.text("proposals-master-bonuses", None)).font(theme::bold(12.0)).color(theme::MUTED));
        ui.add_space(4.0);
        for (key, v) in [("proposals-master-bonus-top4-label", k.bonus_top4), ("proposals-master-bonus-league-label", k.bonus_league), ("proposals-master-bonus-continental-label", k.bonus_continental)] {
            let (value, shade) = if v > 0 { (format::mi(t, v), GOLD) } else { (t.text("proposals-master-none", None), theme::MUTED) };
            line(ui, glyphs::TROPHY, &t.text(key, None), &value, shade);
        }
        ui.add_space(4.0);
        let best = k.yearly + k.bonus_top4.max(0) + k.bonus_league.max(0) + k.bonus_continental.max(0);
        let note = if best > k.yearly { t.text("proposals-master-best", Some(&args([("amount", format::mi(t, best))]))) } else { t.text("proposals-master-no-bonus", None) };
        ui.label(egui::RichText::new(note).font(theme::regular(11.5)).color(theme::MUTED));
        // the button at the bottom of every card
        let room = ui.available_height() - 34.0;
        if room > 0.0 {
            ui.add_space(room);
        }
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            if controls::button(ui, &t.text("proposals-master-sign", None), controls::Kind::Primary, true).clicked() {
                sign = true;
            }
        });
    });
    sign
}

/// A row of a card: icon, label on the left, value on the right.
fn line(ui: &mut egui::Ui, icon: &str, label: &str, value: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.set_min_height(22.0);
        widgets::icon_glyph(ui, icon, 13.0, theme::MUTED);
        ui.add_space(2.0);
        ui.label(egui::RichText::new(label).font(theme::regular(12.5)).color(theme::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(value).font(theme::bold(12.5)).color(color));
        });
    });
}

/// The investor's offer, while it waits.
pub fn investor_window(s: &mut CareerScreen, ctx: &egui::Context, t: &Translator, _files: &GameFiles) {
    let Some(offer) = s.career.world.mods.investor.shown.clone() else { return };
    let Some(me) = s.career.human_club() else { return };
    let club = s.career.world.club(me).name.clone();
    let investor = brasfoot_model::brands::owner(offer.investor);
    let mut answer = None;
    let frame = egui::Frame::new().fill(theme::PANEL).inner_margin(egui::Margin { left: 18, right: 18, top: 16, bottom: 12 });
    let mut keep = true;
    motion::dialog(ctx, "investor-offer", &mut keep, vec2(600.0, 310.0), frame, |ui, _| {
        modkit::title(ui, &t.text("proposals-investor-title", None), 15.0);
        modkit::text(ui, &t.text("proposals-investor-intro", Some(&args([("investor", investor.clone()), ("club", club.clone())]))), 12.0, theme::MUTED);
        ui.add_space(12.0);
        modkit::item(None, None).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(&investor).font(theme::bold(16.0)).color(Color32::WHITE));
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t.text("proposals-investor-now", Some(&args([("amount", format::mi(t, offer.now))])))).font(theme::bold(14.0)));
            ui.label(egui::RichText::new(t.text("proposals-investor-yearly", Some(&args([("amount", format::mi(t, offer.yearly))])))).font(theme::bold(14.0)));
            ui.add_space(6.0);
            for key in ["proposals-investor-note-1", "proposals-investor-note-2", "proposals-investor-note-3"] {
                ui.label(egui::RichText::new(t.text(key, None)).font(theme::regular(12.0)).color(theme::MUTED));
            }
        });
        ui.add_space(12.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("proposals-investor-accept", None), controls::Kind::Primary, true).clicked() {
                answer = Some(true);
            }
            if controls::button(ui, &t.text("proposals-investor-refuse", None), controls::Kind::Secondary, true).clicked() {
                answer = Some(false);
            }
        });
    });
    if let Some(accept) = answer {
        let career = &mut s.career;
        career.systems.with(&mut career.world, &mut career.runtime, |m| if accept { m.accept_investor() } else { m.refuse_investor() });
    }
}
