//! Not in the original: every contract of the squad renewed at once. For the duration picked,
//! each player signs at the salary he would accept on his own contract screen (the least he
//! takes, up to the limit), the time added to the end of his contract.

use std::collections::HashSet;

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{ClubId, PlayerId};
use brasfoot_simulation::human::contract::{self, DURATIONS};
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::modkit::{self, SortKey};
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
    /// The players the human unticked: every other one is renewed.
    skipped: HashSet<PlayerId>,
}

impl RenewAllState {
    pub fn new(club: ClubId) -> Self {
        RenewAllState { club, duration: 1, skipped: HashSet::new() }
    }
}

/// A row of the list: the player, his overall, his contract's end now and after, his salary now
/// and after.
struct Row {
    player: PlayerId,
    overall: i32,
    until: i64,
    new_until: i64,
    salary: i32,
    new_salary: i32,
}

/// The column of the tick boxes, before the player's.
const TICK: f32 = 34.0;
const ROW: f32 = 28.0;

pub fn window(s: &mut CareerScreen, state: &mut RenewAllState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let mut renew = false;
    motion::dialog(ctx, "renew-all", open, egui::vec2(900.0, 640.0), frame, |ui, open| {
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
                // the squad's Overall: with the stars of his position
                let overall = brasfoot_engine::tactics::best_value(world, p) + brasfoot_engine::stars::squad_bonus(world, p);
                Some(Row { player: p, overall, until: x.contract_until, new_until: x.contract_until.max(today) + DURATIONS[state.duration] * DAY, salary: x.salary, new_salary })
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
        let count = |skipped: &HashSet<PlayerId>| rows.iter().filter(|r| !skipped.contains(&r.player)).count();
        // the list in a block of its own
        modkit::framed(ui, None, |ui| {
            // the rows leave the scroll bar its lane; the footer keeps its room below the block
            let list_height = ui.available_height() - 90.0 - 14.0;
            let width = ui.available_width() - modkit::lane(ui, rows.len(), ROW, list_height - 28.0);
            let columns = [
                (t.text("renew-all-header-player", None), 0.29),
                (t.text("squad-column-rating", None), 0.11),
                (t.text("renew-all-header-until", None), 0.29),
                (t.text("renew-all-header-salary", None), 0.31),
            ];
            let widths = modkit::spread(&columns, width - TICK);
            // where each column starts, from the row's left
            let starts: Vec<f32> = widths.iter().scan(TICK, |x, w| {
                let start = *x;
                *x += w;
                Some(start)
            }).collect();
            let keys: Vec<Vec<SortKey>> = rows
                .iter()
                .map(|r| vec![SortKey::Text(world.player(r.player).name.clone()), SortKey::Number(r.overall as f64), SortKey::Number(r.until as f64), SortKey::Number(r.salary as f64)])
                .collect();
            let (order, header) = modkit::sort_header_after(ui, "renew-all", TICK, &columns, &widths, &keys);
            let tick = egui::Rect::from_center_size(egui::pos2(header.left() + TICK / 2.0, header.center().y), egui::vec2(18.0, 18.0));
            let every = ui.interact(tick.expand(4.0), ui.make_persistent_id("renew-all-every"), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            let all = !rows.is_empty() && count(&state.skipped) == rows.len();
            every.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, all, ""));
            if every.clicked() {
                state.skipped = if all { rows.iter().map(|r| r.player).collect() } else { HashSet::new() };
            }
            let ticked = count(&state.skipped);
            let shown = if ticked == 0 { Tick::Off } else if ticked == rows.len() { Tick::On } else { Tick::Some };
            tick_box(ui.painter(), tick, shown, every.hovered());
            ui.add_space(2.0);
            egui::ScrollArea::vertical().id_salt("renew-all-list").max_height(list_height - 28.0).auto_shrink([false, false]).show(ui, |ui| {
                for &i in &order {
                    let r = &rows[i];
                    let x = world.player(r.player);
                    let (rect, row) = ui.allocate_exact_size(egui::vec2(ui.available_width(), ROW), egui::Sense::click());
                    let row = row.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if row.clicked() && !state.skipped.remove(&r.player) {
                        state.skipped.insert(r.player);
                    }
                    let on = !state.skipped.contains(&r.player);
                    row.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, on, &x.name));
                    let painter = ui.painter_at(rect);
                    if row.hovered() {
                        painter.rect_filled(rect, 6.0, theme::HOVER);
                    }
                    let tick = egui::Rect::from_center_size(egui::pos2(rect.left() + TICK / 2.0, rect.center().y), egui::vec2(18.0, 18.0));
                    tick_box(&painter, tick, if on { Tick::On } else { Tick::Off }, row.hovered());
                    let y = rect.center().y;
                    let left = rect.left() + starts[0] + 6.0;
                    widgets::paint_position_badge(&painter, t, egui::pos2(left + 10.0, y), x.position);
                    let name = egui::Rect::from_min_max(egui::pos2(left + 28.0, rect.top()), egui::pos2(rect.left() + starts[1] - 4.0, rect.bottom()));
                    painter.with_clip_rect(name).text(name.left_center(), egui::Align2::LEFT_CENTER, &x.name, theme::bold(13.0), if on { theme::TEXT } else { theme::MUTED });
                    let (main, new) = if on {
                        (theme::TEXT, if r.new_salary > r.salary { theme::WARN } else { theme::GOOD })
                    } else {
                        (theme::MUTED, theme::MUTED)
                    };
                    let overall = if on { theme::rating_color(r.overall) } else { theme::MUTED };
                    painter.text(egui::pos2(rect.left() + starts[1] + 6.0, y), egui::Align2::LEFT_CENTER, r.overall.to_string(), theme::bold(13.0), overall);
                    let dates = format!("{}  →  {}", format::date(t, clock, r.until), format::date(t, clock, r.new_until));
                    painter.text(egui::pos2(rect.left() + starts[2] + 6.0, y), egui::Align2::LEFT_CENTER, dates, theme::regular(13.0), main);
                    let mut at = rect.left() + starts[3] + 6.0;
                    for (text, font, color) in [
                        (format::money(t, r.salary as i64), theme::regular(13.0), theme::MUTED),
                        ("→".to_string(), theme::regular(13.0), theme::MUTED),
                        (format::money(t, r.new_salary as i64), theme::bold(13.0), new),
                    ] {
                        at = painter.text(egui::pos2(at, y), egui::Align2::LEFT_CENTER, text, font, color).right() + 6.0;
                    }
                }
            });
        });
        ui.add_space(8.0);
        let ticked = count(&state.skipped);
        let before: i64 = rows.iter().map(|r| r.salary as i64).sum();
        let after: i64 = rows.iter().map(|r| if state.skipped.contains(&r.player) { r.salary } else { r.new_salary } as i64).sum();
        let a = args([("before", format::money(t, before)), ("after", format::money(t, after))]);
        ui.label(egui::RichText::new(t.text("renew-all-payroll", Some(&a))).font(theme::bold(13.0)));
        let main = t.text("renew-all-button", Some(&args([("count", ticked)])));
        let (cancel, confirm) = form::footer_enabled(ui, &t.text("contract-renewal-button-cancel", None), &main, ticked > 0);
        if cancel {
            *open = false;
        }
        if confirm && ticked > 0 {
            renew = true;
            *open = false;
        }
    });
    if renew {
        let players: Vec<PlayerId> = contract::renewable(&s.career.world, state.club).into_iter().filter(|p| !state.skipped.contains(p)).collect();
        let signed = contract::renew_all(&mut s.career.world, &players, state.duration);
        s.status = Some((t.text("renew-all-done", Some(&args([("count", signed.len())]))), theme::GOOD));
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tick {
    On,
    Off,
    /// Some of the list ticked, the box of the header.
    Some,
}

/// A tick box drawn here: the game's blue filled when ticked, an outline when not.
fn tick_box(painter: &egui::Painter, rect: egui::Rect, tick: Tick, hovered: bool) {
    if tick == Tick::Off {
        painter.rect_stroke(rect.shrink(0.5), 4.0, Stroke::new(1.5, if hovered { theme::MUTED } else { theme::GRID }), egui::StrokeKind::Inside);
        return;
    }
    painter.rect_filled(rect, 4.0, if hovered { theme::ACCENT_HOVER } else { theme::ACCENT });
    let c = rect.center();
    let mark = Stroke::new(2.0, egui::Color32::WHITE);
    if tick == Tick::On {
        painter.line(vec![c + egui::vec2(-4.5, 0.0), c + egui::vec2(-1.5, 3.0), c + egui::vec2(4.5, -3.5)], mark);
    } else {
        painter.line_segment([c + egui::vec2(-4.0, 0.0), c + egui::vec2(4.0, 0.0)], mark);
    }
}
