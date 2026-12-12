//! Not in the original: every contract of the squad renewed at once. For the duration picked,
//! each player signs at the salary he would accept on his own contract screen (the least he
//! takes, up to the limit), the time added to the end of his contract.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{ClubId, PlayerId};
use brasfoot_simulation::human::contract::{self, DURATIONS};
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{form, widgets};
use crate::{format, glyphs, motion, theme};

const DAY: i64 = 86_400_000;

/// The durations of the contract screen.
const DURATION_KEYS: [&str; 4] = [
    "contract-renewal-duration-6-months",
    "contract-renewal-duration-1-year",
    "contract-renewal-duration-2-years",
    "contract-renewal-duration-3-years",
];

pub struct RenewAllState {
    pub club: ClubId,
    /// An index of [`DURATIONS`]; a year at first.
    duration: usize,
}

impl RenewAllState {
    pub fn new(club: ClubId) -> Self {
        RenewAllState { club, duration: 1 }
    }
}

/// A row of the list: the player, his contract's end now and after, his salary now and after.
struct Row {
    player: PlayerId,
    until: i64,
    new_until: i64,
    salary: i32,
    new_salary: i32,
}

pub fn window(s: &mut CareerScreen, state: &mut RenewAllState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let mut renew = false;
    motion::dialog(ctx, "renew-all", open, egui::vec2(820.0, 640.0), frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::CONTRACT), &t.text("renew-all-title", None)) {
            *open = false;
        }
        let world = &s.career.world;
        let clock = &s.career.runtime.clock;
        let today = world.today_millis();
        let players = contract::renewable(world, state.club);
        let rows: Vec<Row> = players
            .iter()
            .filter_map(|&p| {
                let new_salary = contract::renewal_salary(world, p, state.duration)?;
                let x = world.player(p);
                Some(Row { player: p, until: x.contract_until, new_until: x.contract_until.max(today) + DURATIONS[state.duration] * DAY, salary: x.salary, new_salary })
            })
            .collect();
        ui.label(egui::RichText::new(t.text("renew-all-intro", None)).font(theme::regular(13.0)).color(theme::MUTED));
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t.text("contract-renewal-label-duration", None)).font(theme::bold(13.0)));
            egui::ComboBox::from_id_salt("renew-all-duration").width(140.0).selected_text(t.text(DURATION_KEYS[state.duration], None)).show_ui(ui, |ui| {
                for (i, key) in DURATION_KEYS.iter().enumerate() {
                    ui.selectable_value(&mut state.duration, i, t.text(key, None));
                }
            });
        });
        ui.add_space(10.0);
        let width = ui.available_width();
        let columns = [
            (t.text("renew-all-header-player", None), 0.34),
            (t.text("renew-all-header-until", None), 0.33),
            (t.text("renew-all-header-salary", None), 0.33),
        ];
        let (header, _) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::hover());
        ui.painter().rect_filled(header, 6.0, theme::HEADER);
        let mut x = header.left();
        for (text, share) in &columns {
            ui.painter().text(egui::pos2(x + 8.0, header.center().y), egui::Align2::LEFT_CENTER, text, theme::bold(12.0), crate::screens::modkit::GOLD);
            x += width * share;
        }
        ui.add_space(2.0);
        egui::ScrollArea::vertical().id_salt("renew-all-list").max_height(ui.available_height() - 90.0).auto_shrink([false, false]).show(ui, |ui| {
            for r in &rows {
                let x = world.player(r.player);
                ui.horizontal(|ui| {
                    ui.set_height(28.0);
                    let start = ui.cursor().left();
                    ui.allocate_ui(egui::vec2(width * 0.34, 24.0), |ui| {
                        ui.horizontal(|ui| {
                            widgets::paint_position_badge(ui.painter(), t, ui.cursor().left_center() + egui::vec2(12.0, 0.0), x.position);
                            ui.add_space(28.0);
                            ui.label(egui::RichText::new(&x.name).font(theme::bold(13.0)));
                        });
                    });
                    ui.add_space(start + width * 0.34 - ui.cursor().left());
                    let dates = format!("{}  →  {}", format::date(t, clock, r.until), format::date(t, clock, r.new_until));
                    ui.label(egui::RichText::new(dates).font(theme::regular(13.0)));
                    ui.add_space(start + width * 0.67 - ui.cursor().left());
                    let color = if r.new_salary > r.salary { theme::WARN } else { theme::GOOD };
                    ui.label(egui::RichText::new(format::money(t, r.salary as i64)).font(theme::regular(13.0)).color(theme::MUTED));
                    ui.label(egui::RichText::new("→").font(theme::regular(13.0)).color(theme::MUTED));
                    ui.label(egui::RichText::new(format::money(t, r.new_salary as i64)).font(theme::bold(13.0)).color(color));
                });
            }
        });
        ui.add_space(8.0);
        let before: i64 = rows.iter().map(|r| r.salary as i64).sum();
        let after: i64 = rows.iter().map(|r| r.new_salary as i64).sum();
        let a = args([("before", format::money(t, before)), ("after", format::money(t, after))]);
        ui.label(egui::RichText::new(t.text("renew-all-payroll", Some(&a))).font(theme::bold(13.0)));
        let main = t.text("renew-all-button", Some(&args([("count", rows.len())])));
        let (cancel, confirm) = form::footer(ui, &t.text("contract-renewal-button-cancel", None), &main);
        if cancel {
            *open = false;
        }
        if confirm && !rows.is_empty() {
            renew = true;
            *open = false;
        }
    });
    if renew {
        let players = contract::renewable(&s.career.world, state.club);
        let signed = contract::renew_all(&mut s.career.world, &players, state.duration);
        s.status = Some((t.text("renew-all-done", Some(&args([("count", signed.len())]))), theme::GOOD));
    }
}
