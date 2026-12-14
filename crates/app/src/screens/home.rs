//! The main screen (`a.eg`): on the left the club card, next match, `Escalar Time` and the
//! selected player's card `components.m`; on the right the squad table (`b.Q`, with the mod's
//! Rating column). The original paints the left side in the club's colors (`ah.kB()`,
//! `ah.kC()`) and lets the player change them (`J-a-bb`); here the whole app keeps one theme.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::PlayerId;
use eframe::egui::{self, Color32, Stroke};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{contract, player_actions, player_table};
use crate::screens::widgets::{self, crest};
use crate::{format, glyphs, motion, theme, view};

/// The room between the main screen's blocks.
const GAP: f32 = 10.0;
/// The club's strip.
const CLUB_STRIP: f32 = 68.0;
/// The next match's block: its title, the rival and the round, then the day's buttons.
const MATCH_BLOCK: f32 = 194.0;
/// The day's buttons: two rows.
const PLAY: f32 = 76.0;
/// The player's card on the block under the next match; when the window is too short for it
/// and the club's shortcuts as a list, the shortcuts go to one row of icons.
const CARD: f32 = 322.0;
/// The club's block as one row of icons.
const CLUB_ROW: f32 = 40.0;

/// Not in the original: the main screen as blocks side by side on one background, none over
/// another: the club on top; under it, on the left, the next match, the selected player and the
/// club's shortcuts and, beside them, the squad, the column and the table ending together.
pub fn show(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) {
    let full = ui.available_rect_before_wrap();
    ui.allocate_rect(full, egui::Sense::hover());
    let club = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), CLUB_STRIP));
    card(ui, club, egui::Margin::symmetric(14, 10), |ui| club_strip(s, ui, t, files));
    let side = (full.width() * 0.23).clamp(270.0, 320.0);
    let body_top = club.bottom() + GAP;
    let next = egui::Rect::from_min_size(egui::pos2(full.left(), body_top), egui::vec2(side, MATCH_BLOCK));
    card(ui, next, egui::Margin::symmetric(14, 12), |ui| match_block(s, ui, t, files));
    let list = shortcuts(s);
    let listed_height = 24.0 + 26.0 + list.len() as f32 * LINK;
    let column = full.bottom() - next.bottom() - GAP;
    let listed = column - listed_height - GAP - 24.0 >= CARD;
    let links_height = if listed { listed_height } else { CLUB_ROW };
    let player = egui::Rect::from_min_max(egui::pos2(full.left(), next.bottom() + GAP), egui::pos2(full.left() + side, full.bottom() - links_height - GAP));
    card(ui, player, egui::Margin::symmetric(14, 12), |ui| player_panel(s, ui, t, files));
    let links = egui::Rect::from_min_max(egui::pos2(full.left(), player.bottom() + GAP), egui::pos2(full.left() + side, full.bottom()));
    card(ui, links, egui::Margin::symmetric(14, if listed { 12 } else { 5 }), |ui| club_panel(s, ui, t, &list, listed));
    let table = egui::Rect::from_min_max(egui::pos2(full.left() + side + GAP, body_top), full.right_bottom());
    card(ui, table, egui::Margin::same(1), |ui| {
        egui::ScrollArea::horizontal().id_salt("squad-scroll").show(ui, |ui| squad_table(s, ui, t, files));
    });
}

/// A block of the main screen: the panel's fill and border, its contents inside the margin.
fn card(ui: &mut egui::Ui, rect: egui::Rect, margin: egui::Margin, add: impl FnOnce(&mut egui::Ui)) {
    ui.painter().rect(rect, 8.0, theme::PANEL, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let inner = egui::Rect::from_min_max(rect.min + egui::vec2(margin.left as f32, margin.top as f32), rect.max - egui::vec2(margin.right as f32, margin.bottom as f32));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(inner.expand(1.0));
    add(&mut child);
}

/// `Fq`, `ug`, `a_`, `ze`, `uh` and the confidence bars: the crest, the club's and the coach's
/// names, the league place, then the confidences, the cash and the messages on the right.
fn club_strip(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) {
    let mut open_messages = false;
    let national = s.career.human_national_team().map(|(_, team)| team);
    let (count, count_tip) = squad_count(s, t);
    let world = &s.career.world;
    let club = world.club(s.club);
    let row = ui.max_rect();
    ui.allocate_ui_with_layout(row.size(), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        crest(ui, files, world, s.club, 46.0);
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(widgets::club_name(t, world, s.club)).font(theme::bold(18.0)).color(egui::Color32::WHITE));
                if let Some(coach) = club.coach {
                    // not in the original: the World Cups he won as a coach
                    let id = world.coach(coach).id;
                    let cups = world.game.world_cup.map_or(0, |c| world.competition(c).titles.iter().filter(|x| x.champion_coach >= 0 && x.champion_coach == id).count());
                    if cups > 0 {
                        ui.add_space(6.0);
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        widgets::paint_world_cup(ui.painter(), rect, cups);
                        response.on_hover_text(t.text("coach-world-cups", Some(&args([("count", cups)]))));
                    }
                }
            });
            // the coach and `uh`: the next match's competition, with the club's place from the
            // second round on
            let mut parts = Vec::new();
            if let Some(coach) = club.coach {
                parts.push(world.coach(coach).name.clone());
            }
            if let Some(m) = view::next_match(world, s.club)
                && let Some(c) = world.game_match(m).competition
            {
                let name = widgets::competition_name(t, world, c);
                parts.push(match view::shown_place(world, world.game_match(m).stage, s.club) {
                    Some(place) => t.text("home-league-place", Some(&args([("competition", name), ("place", place.to_string())]))),
                    None => name,
                });
            }
            // not in the original here: the squad count, after the competition
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                parts.push(String::new());
                ui.label(egui::RichText::new(parts.join("   ·   ")).font(theme::regular(12.0)).color(theme::MUTED));
                widgets::icon_glyph(ui, glyphs::USERS, 13.0, theme::MUTED);
                ui.add_space(5.0);
                let label = ui.label(egui::RichText::new(&count).font(theme::regular(12.0)).color(theme::MUTED));
                if let Some(tip) = &count_tip {
                    label.on_hover_text(tip);
                }
            });
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            // ze: the unread messages; a click opens the message center (eg.rm())
            // not in the original: only this menu's inbox, the club's or the national team's
            let is_national = brasfoot_engine::clubs::is_national_team(world, s.club);
            let unread = club.coach.map(|c| crate::screens::messages::inbox(world, c, is_national).into_iter().filter(|&i| !world.coach(c).messages[i].read).count()).unwrap_or(0);
            if pill(ui, glyphs::MESSAGES, &unread.to_string(), if unread > 0 { theme::ACCENT } else { theme::MUTED }, &t.text("message-center-title", None)).clicked() && club.coach.is_some() {
                open_messages = true;
            }
            ui.add_space(8.0);
            // not in the original: a national team has no money of its own, its players' clubs
            // pay; the line stays, at zero, so the strip looks like a club's
            let cash = if is_national { "0".to_owned() } else { format::money(t, club.cash) };
            pill(ui, glyphs::CASH, &cash, theme::GOOD, &t.text("home-cash-tip", None));
            ui.add_space(20.0);
            // not in the original: on the national team, the federation's and the fans'
            // confidence in him there, not at his club
            let job = (national == Some(s.club)).then(|| {
                let start = brasfoot_model::mods::NationalJob::START;
                brasfoot_simulation::national_job::job_of(world, s.club).map_or((start, start), |j| (j.board, j.fans))
            });
            if let Some((board, fans)) = job {
                let a = args([("limit", brasfoot_model::mods::NationalJob::SACKED_BELOW)]);
                meter(ui, &t.text("home-meter-fans", None), fans).on_hover_text(t.text("home-national-fans-tip", None));
                ui.add_space(16.0);
                meter(ui, &t.text("home-meter-federation", None), board).on_hover_text(t.text("home-national-board-tip", Some(&a)));
            } else if let Some(coach) = club.coach {
                let c = world.coach(coach);
                let fan_tip = fan_tooltip(t, world, &s.career.systems.config);
                meter(ui, &t.text("home-meter-fans", None), c.fan_support).on_hover_text(fan_tip);
                ui.add_space(16.0);
                meter(ui, &t.text("home-meter-board", None), c.board_confidence);
            }
        });
    });
    if open_messages {
        s.messages_state = Default::default();
        s.messages_open = true;
    }
}

/// A confidence: its name and percentage over a slim bar.
fn meter(ui: &mut egui::Ui, label: &str, value: i32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(132.0, 34.0), egui::Sense::hover());
    let p = ui.painter();
    p.text(rect.left_top() + egui::vec2(0.0, 2.0), egui::Align2::LEFT_TOP, label, theme::regular(11.5), theme::MUTED);
    let color = if value >= 60 {
        theme::GOOD
    } else if value >= 35 {
        theme::WARN
    } else {
        theme::BAD
    };
    p.text(rect.right_top() + egui::vec2(0.0, 1.0), egui::Align2::RIGHT_TOP, format!("{value}%"), theme::bold(12.0), theme::TEXT);
    let bar = egui::Rect::from_min_size(egui::pos2(rect.left(), rect.bottom() - 8.0), egui::vec2(rect.width(), 6.0));
    p.rect_filled(bar, 3.0, theme::HEADER);
    p.rect_filled(egui::Rect::from_min_size(bar.min, egui::vec2(bar.width() * value.clamp(0, 100) as f32 / 100.0, bar.height())), 3.0, color);
    response
}

/// A value with its icon in a rounded box (the cash, the messages); clickable.
fn pill(ui: &mut egui::Ui, glyph: &str, text: &str, tint: Color32, tip: &str) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), theme::bold(13.0), theme::TEXT);
    let size = egui::vec2(galley.size().x + 46.0, 34.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hover = motion::toward(ui.ctx(), response.id, response.hovered(), motion::HOVER);
    ui.painter().rect(rect, 8.0, motion::mix(theme::CARD, theme::CARD_HOVER, hover), Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    widgets::paint_icon(ui.painter(), egui::Rect::from_center_size(egui::pos2(rect.left() + 18.0, rect.center().y), egui::vec2(18.0, 18.0)), glyph, tint);
    ui.painter().galley(egui::pos2(rect.left() + 34.0, rect.center().y - galley.size().y / 2.0), galley, theme::TEXT);
    response.on_hover_text(tip)
}

/// The `Próximo Jogo` block (`vz`, `yt`, `vw`, `Bj`, `zb`): whom and where, with the
/// head-to-head; the rival, the round and the kick-off; the day's buttons at its foot.
fn match_block(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) {
    let inner = ui.max_rect();
    let mut open_head_to_head = false;
    {
        let world = &s.career.world;
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        match view::next_match(world, s.club) {
            None => {
                ui.label(egui::RichText::new(t.text("home-no-next-match", None)).font(theme::regular(13.0)).color(theme::MUTED));
            }
            Some(m) => {
                let g = world.game_match(m);
                let home = g.home == Some(s.club);
                let derby = brasfoot_simulation::matchday_rivalry(world, m);
                let key = match (home, derby) {
                    (true, false) => "home-next-home",
                    (false, false) => "home-next-away",
                    (true, true) => "home-next-home-derby",
                    (false, true) => "home-next-away-derby",
                };
                let rival = if home { g.away } else { g.home };
                // the title, the head-to-head (zb) at its right
                ui.allocate_ui_with_layout(egui::vec2(inner.width(), 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(t.text(key, None).to_uppercase()).font(theme::bold(10.5)).color(if derby { theme::STAR } else { theme::MUTED }));
                    if rival.is_some() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::icon_button(ui, glyphs::HEAD_TO_HEAD, 16.0, theme::ACCENT, true).on_hover_text(t.text("history-menu-head-to-head", None)).clicked() {
                                open_head_to_head = true;
                            }
                        });
                    }
                });
                ui.add_space(10.0);
                ui.horizontal_top(|ui| {
                    if let Some(r) = rival {
                        crest(ui, files, world, r, 42.0);
                        ui.add_space(12.0);
                    }
                    ui.vertical(|ui| {
                        ui.set_max_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 3.0;
                        if let Some(r) = rival {
                            let name = match view::shown_place(world, g.stage, r) {
                                Some(p) => t.text("home-rival-place", Some(&args([("club", widgets::club_name(t, world, r)), ("place", p.to_string())]))),
                                None => widgets::club_name(t, world, r),
                            };
                            ui.add(egui::Label::new(egui::RichText::new(name).font(theme::bold(15.0)).color(egui::Color32::WHITE)).truncate());
                        }
                        ui.add(egui::Label::new(egui::RichText::new(widgets::match_round_text(t, world, m)).font(theme::regular(12.5)).color(theme::TEXT)).truncate());
                        // not in the game: the match's kick-off slot
                        let clock = &s.career.runtime.clock;
                        if let (Some(k), Some(day)) = (crate::kickoff::Kickoffs::new(world).of(world, clock, m), world.game.days.get(g.day.max(0) as usize)) {
                            ui.add(egui::Label::new(egui::RichText::new(format::kickoff_with_date(t, clock, day.date, k)).font(theme::regular(12.0)).color(theme::MUTED)).truncate());
                        }
                    });
                });
            }
        }
    }
    if open_head_to_head {
        s.open_head_to_head();
    }
    let buttons = egui::Rect::from_min_max(egui::pos2(inner.left(), inner.bottom() - PLAY), inner.right_bottom());
    s.play_button(ui, t, files, buttons);
}

/// A shortcut of the club, under the player's card.
#[derive(Clone, Copy, PartialEq)]
enum Shortcut {
    Trophies,
    Record,
    Loans,
    RenewAll,
    NationalCall,
    LeaveNational,
}

/// The club's shortcuts on the screen's team.
fn shortcuts(s: &CareerScreen) -> Vec<Shortcut> {
    let national = s.career.human_national_team().map(|(_, team)| team);
    let mut list = vec![Shortcut::Trophies, Shortcut::Record];
    // not in the original: a national team lends no one
    if national != Some(s.club) {
        list.push(Shortcut::Loans);
    }
    // not in the original: every contract of the squad renewed at once
    if s.career.human_club() == Some(s.club) {
        list.push(Shortcut::RenewAll);
    }
    // not in the original: the call-up of the national team the human coaches; leaving it, a
    // second click confirms
    if national == Some(s.club) {
        list.push(Shortcut::NationalCall);
        list.push(Shortcut::LeaveNational);
    }
    list
}

/// The block under the next match: the selected player's card (`components.m`); on a short
/// window it scrolls.
fn player_panel(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) {
    // a national team's players belong to their clubs: in its squad they stay selected
    if s.selected_player.is_some_and(|p| s.career.world.player(p).club != Some(s.club) && !s.career.world.club(s.club).squad.contains(&p)) {
        s.selected_player = None;
    }
    let Some(p) = s.selected_player.or_else(|| listed_squad(&s.career.world, s.club).first().copied()) else { return };
    let room = ui.available_height();
    let tight = room < CARD + 8.0;
    egui::ScrollArea::vertical().id_salt("player-card").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
        player_card(s, ui, t, files, p, tight);
    });
}

/// The block at the column's foot: the club's shortcuts (`Iv`) under its title; on a short
/// window one row of icons.
fn club_panel(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, list: &[Shortcut], listed: bool) {
    let (mut open_record, mut open_loans, mut leave_national) = (false, false, false);
    let national = s.career.human_national_team().is_some_and(|(_, team)| team == s.club);
    let leave_id = egui::Id::unique(("leave-national-armed", s.club));
    let armed = ui.data(|d| d.get_temp::<bool>(leave_id).unwrap_or(false));
    let look = |shortcut: Shortcut| -> (&'static str, String, Color32) {
        match shortcut {
            Shortcut::Trophies => (glyphs::TROPHY, t.text("trophies-title", None), theme::STAR),
            Shortcut::Record => (glyphs::CLUB_RECORD, t.text("home-club-record", None), theme::ACCENT),
            Shortcut::Loans => (glyphs::LOANS, t.text("home-loaned-players", None), theme::GOOD),
            Shortcut::RenewAll => (glyphs::CONTRACT, t.text("renew-all-title", None), theme::STAR),
            Shortcut::NationalCall => (glyphs::USERS, t.text("home-national-call", None), theme::STAR),
            Shortcut::LeaveNational => (glyphs::LEAVE, t.text(if armed { "home-national-leave-confirm-short" } else { "home-national-leave" }, None), theme::TEXT_RED),
        }
    };
    let width = ui.available_width();
    let mut clicked = None;
    let mut leave_button = None;
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
    // the title, or the icons
    ui.allocate_ui_with_layout(egui::vec2(width, if listed { 18.0 } else { 30.0 }), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        if listed {
            let title = if national { "home-panel-national" } else { "home-panel-club" };
            ui.label(egui::RichText::new(t.text(title, None).to_uppercase()).font(theme::bold(10.5)).color(theme::MUTED));
        } else {
            ui.spacing_mut().item_spacing.x = 12.0;
            for &shortcut in list {
                let (glyph, text, tint) = look(shortcut);
                let response = widgets::icon_button(ui, glyph, 20.0, tint, true).on_hover_text(text);
                if response.clicked() {
                    clicked = Some(shortcut);
                }
                if shortcut == Shortcut::LeaveNational {
                    leave_button = Some(response);
                }
            }
        }
    });
    if listed {
        ui.add_space(8.0);
        for &shortcut in list {
            let (glyph, text, tint) = look(shortcut);
            let response = link(ui, glyph, &text, tint);
            if response.clicked() {
                clicked = Some(shortcut);
            }
            if shortcut == Shortcut::LeaveNational {
                leave_button = Some(response);
            }
        }
    }
    if let Some(button) = leave_button {
        if clicked == Some(Shortcut::LeaveNational) {
            if armed {
                leave_national = true;
            } else {
                s.status = Some((t.text("home-national-leave-confirm", None), theme::WARN));
            }
            ui.data_mut(|d| d.insert_temp(leave_id, !armed));
        }
        if armed && !button.hovered() && button.ctx.input(|i| i.pointer.any_click()) {
            ui.data_mut(|d| d.insert_temp(leave_id, false));
        }
    }
    match clicked {
        Some(Shortcut::Trophies) => {
            s.trophies_club = Some(s.club);
            s.trophies_open = true;
        }
        Some(Shortcut::Record) => open_record = true,
        Some(Shortcut::Loans) => open_loans = true,
        Some(Shortcut::RenewAll) => s.renew_all = Some(crate::screens::renew_all::RenewAllState::new(s.club)),
        Some(Shortcut::NationalCall) => s.national_call = Some(crate::screens::national_call::NationalCallState::new(s.club)),
        Some(Shortcut::LeaveNational) | None => {}
    }
    // HY: qP, the club's history (J-a-hw); Ic: qO, the loans (J-a-bs)
    if open_record {
        s.club_history = Some(s.club);
    }
    if open_loans {
        s.loans = Some(s.club);
    }
    if leave_national {
        match s.career.leave_national_team() {
            Ok(()) => {
                if let Some(mine) = s.career.human_club() {
                    s.club = mine;
                    s.selected_player = None;
                }
                s.status = Some((t.text("home-national-left", None), theme::GOOD));
            }
            Err(e) => s.status = Some((e, theme::WARN)),
        }
    }
}

/// The squad count on the club's strip, with its tip. Not in the
/// original: a national team counts up to its call-up.
fn squad_count(s: &CareerScreen, t: &Translator) -> (String, Option<String>) {
    let count = s.career.world.club(s.club).squad.len();
    let mut tip = None;
    let line = if brasfoot_engine::clubs::is_national_team(&s.career.world, s.club) {
        let covers = brasfoot_simulation::national_teams::covers(&s.career.world, s.club);
        if covers > 0 {
            tip = Some(t.text("squad-count-national-tip", Some(&args([("covers", covers)]))));
        }
        t.text("squad-count-national", Some(&args([("count", count), ("max", brasfoot_simulation::national_teams::SQUAD_MAX), ("covers", covers)])))
    } else {
        t.text("squad-count", Some(&args([("count", count)])))
    };
    (t.text("home-squad-size", Some(&args([("count", line)]))), tip)
}

/// A shortcut's height.
const LINK: f32 = 30.0;

/// A shortcut of the club: its icon and name on a row that lights up under the mouse.
fn link(ui: &mut egui::Ui, glyph: &str, text: &str, tint: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), LINK), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
    let hover = motion::toward(ui.ctx(), response.id, response.hovered(), motion::HOVER);
    if hover > 0.0 {
        ui.painter().rect_filled(rect, 6.0, theme::PANEL_HIGH.gamma_multiply(hover));
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    widgets::paint_icon(ui.painter(), egui::Rect::from_center_size(egui::pos2(rect.left() + 14.0, rect.center().y), egui::vec2(17.0, 17.0)), glyph, tint);
    let painter = ui.painter().with_clip_rect(rect);
    painter.text(egui::pos2(rect.left() + 34.0, rect.center().y), egui::Align2::LEFT_CENTER, text, theme::regular(13.0), theme::TEXT);
    response
}

/// The squad as the main screen lists it (`h.y`, `h.a.abe`): position, style, strength, stars
/// first. The original sorts the player's squad in place each time it builds this screen
/// (`eg.qJ`); that comes with the human club's day.
fn listed_squad(world: &brasfoot_model::world::World, club: brasfoot_model::ids::ClubId) -> Vec<PlayerId> {
    let mut squad = world.club(club).squad.clone();
    squad.sort_by(|&a, &b| {
        let (x, y) = (world.player(a), world.player(b));
        x.position.cmp(&y.position).then(x.style.cmp(&y.style)).then(y.strength.cmp(&x.strength)).then(y.star.cmp(&x.star))
    });
    squad
}

/// `components.m`: the selected player: his name, place and contract, value and salary, his
/// numbers and what can be done with him.
fn player_card(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, p: PlayerId, tight: bool) {
    // on a short window the gaps and the rows of numbers close up a little, so the card fits
    let gap = if tight { 7.0 } else { 10.0 };
    let (name, country, position, side, age, contract_until, injured_until, is_injured, market_value, salary, assists, goals, games, career, average, career_average) = {
        let world = &s.career.world;
        let x = world.player(p);
        let today = world.today_millis();
        let (assists, goals, games) = x.season_totals(world.season());
        let career = x.career_totals();
        let average = x.season_average_rating().map(|r| format::rating(t, r)).unwrap_or_else(|| "--".into());
        let career_average = x.career_average_rating().map(|r| format::rating(t, r)).unwrap_or_else(|| "--".into());
        (
            x.name.clone(),
            x.country,
            widgets::position_with_role(t, world, p),
            x.side,
            x.age,
            x.contract_until,
            x.injured_until,
            x.is_injured(today),
            x.market_value,
            x.salary,
            assists,
            goals,
            games,
            career,
            average,
            career_average,
        )
    };
    // another player's card fades in
    let shown = motion::since_change(ui.ctx(), egui::Id::unique("player-card"), egui::Id::unique(p).value(), motion::CONTENT);
    ui.multiply_opacity(0.25 + 0.75 * shown);
    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
    let width = ui.available_width();
    ui.label(egui::RichText::new(t.text("home-panel-player", None).to_uppercase()).font(theme::bold(10.5)).color(theme::MUTED));
    ui.add_space(8.0);
    // the name with the flag
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 22.0), egui::Sense::hover());
    let mut x0 = rect.left();
    if let Some(uri) = files.jar_image(ui.ctx(), &format!("aflags/{}.png", country)) {
        // the flags are square: drawn square, not squeezed
        egui::Image::new(uri).paint_at(ui, egui::Rect::from_center_size(egui::pos2(x0 + 9.0, rect.center().y), egui::vec2(18.0, 18.0)));
        x0 += 26.0;
    }
    let fitted = widgets::fit_text(ui.painter(), &name, theme::bold(16.0), rect.right() - x0);
    ui.painter().text(egui::pos2(x0, rect.center().y), egui::Align2::LEFT_CENTER, fitted, theme::bold(16.0), egui::Color32::WHITE);
    ui.add_space(4.0);
    let line = t.text("home-player-line", Some(&args([("position", position), ("side", t.text(&format!("side-{}", side), None)), ("age", age.to_string())])));
    ui.label(egui::RichText::new(line).font(theme::regular(12.0)).color(theme::MUTED));
    ui.add_space(3.0);
    if is_injured {
        ui.horizontal(|ui| {
            widgets::jar_icon(ui, files, "aicons/icontusao.png", 14.0);
            ui.add_space(4.0);
            ui.label(egui::RichText::new(t.text("player-injured-until", Some(&args([("date", format::date_medium(t, &s.career.runtime.clock, injured_until))])))).font(theme::bold(12.0)).color(theme::TEXT_RED));
        });
    } else {
        let line = t.text("player-contract-until", Some(&args([("date", format::date_medium(t, &s.career.runtime.clock, contract_until))])));
        // not in the game: a contract ending within a month (eg.qr()'s warning) stands out
        if s.career.world.player(p).contract_days_left(s.career.world.today_millis()) < 31 {
            ui.horizontal(|ui| {
                widgets::icon_glyph(ui, glyphs::HOURGLASS, 13.0, theme::WARN);
                ui.add_space(4.0);
                ui.label(egui::RichText::new(line).font(theme::bold(12.0)).color(theme::WARN));
            });
        } else {
            ui.label(egui::RichText::new(line).font(theme::regular(12.0)).color(theme::TEXT));
        }
    }
    ui.add_space(gap);
    // the value and the salary, side by side
    let half = (width - 8.0) / 2.0;
    let (row, _) = ui.allocate_exact_size(egui::vec2(width, 42.0), egui::Sense::hover());
    for (i, (key, amount)) in [("player-value", market_value as i64), ("player-salary", salary as i64)].into_iter().enumerate() {
        let r = egui::Rect::from_min_size(egui::pos2(row.left() + i as f32 * (half + 8.0), row.top()), egui::vec2(half, row.height()));
        ui.painter().rect(r, 6.0, theme::CARD, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
        let label = t.text(key, None).trim_end_matches(':').to_uppercase();
        ui.painter().text(r.left_top() + egui::vec2(10.0, 8.0), egui::Align2::LEFT_TOP, label, theme::bold(10.0), theme::MUTED);
        let full = format::money(t, amount);
        let fits = ui.painter().layout_no_wrap(full.clone(), theme::bold(13.0), theme::TEXT).size().x <= r.width() - 20.0;
        let value = if fits { full } else { format::compact_money(t, amount) };
        ui.painter().text(r.left_bottom() + egui::vec2(10.0, -8.0), egui::Align2::LEFT_BOTTOM, value, theme::bold(13.0), egui::Color32::WHITE);
    }
    ui.add_space(gap);
    // the stats grid: the titles on the left, then season, career and current competition
    let column = width * 0.72 / 3.0;
    let centers = [width * 0.28 + column * 0.5, width * 0.28 + column * 1.5, width * 0.28 + column * 2.5];
    let header = [t.text("home-stats-season", None), t.text("home-stats-career", None), t.text("home-stats-competition", None)];
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 22.0), egui::Sense::hover());
    for (i, h) in header.iter().enumerate() {
        let text = widgets::fit_text(ui.painter(), h, theme::regular(9.5), column - 2.0);
        ui.painter().text(egui::pos2(rect.left() + centers[i], rect.bottom() - 5.0), egui::Align2::CENTER_BOTTOM, text, theme::regular(9.5), theme::MUTED);
    }
    ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(1.0, theme::BORDER));
    for (key, a, b) in [
        ("player-card-games", games.to_string(), career[0].to_string()),
        ("player-card-goals", goals.to_string(), career[1].to_string()),
        ("player-card-assists", assists.to_string(), career[5].to_string()),
        ("player-card-average", average.clone(), career_average.clone()),
    ] {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, if tight { 18.0 } else { 20.0 }), egui::Sense::hover());
        let p = ui.painter();
        p.text(egui::pos2(rect.left(), rect.center().y), egui::Align2::LEFT_CENTER, t.text(key, None).trim_end_matches(':'), theme::regular(12.0), theme::MUTED);
        for (i, v) in [&a, &b, &a].into_iter().enumerate() {
            p.text(egui::pos2(rect.left() + centers[i], rect.center().y), egui::Align2::CENTER_CENTER, v, theme::bold(12.0), theme::TEXT);
        }
    }
    ui.add_space(gap + 2.0);
    // what can be done with him, two buttons a row
    let half = (width - 8.0) / 2.0;
    let mut buttons: Vec<(String, bool, String, u8)> = Vec::new();
    // not in the original: on the national team the human coaches, the actions of the player's
    // club give way to dropping him
    let on_national = s.career.human_national_team().is_some_and(|(_, team)| team == s.club);
    if on_national {
        let world = &s.career.world;
        let locked = brasfoot_simulation::national_job::squad_locked(world, s.club);
        let can = world.club(s.club).squad.len() > brasfoot_simulation::national_teams::SQUAD_MIN && locked.is_none();
        let tip = if let Some(c) = locked {
            crate::screens::national_confirm::locked_text(t, world, c)
        } else if can {
            String::new()
        } else {
            t.text("national-call-short", Some(&args([("min", brasfoot_simulation::national_teams::SQUAD_MIN)])))
        };
        buttons.push((t.text("national-call-drop", None), can, tip, 0));
        buttons.push((t.text("teams-tab-career", None), true, String::new(), 1));
    } else {
        // Vender (qX, a.jc) or, for a player already for sale, Retirar da Venda (qR)
        let listed = s.career.world.player(p).listed_for_sale;
        buttons.push((t.text(if listed { "home-action-unlist" } else { "home-action-sell" }, None), true, String::new(), 2));
        buttons.push((t.text("home-action-contract", None), true, String::new(), 3));
        // qW: only a player over 32 may retire; not in the original: the others' contract can be
        // ended instead
        if player_actions::can_retire(&s.career.world, p) {
            buttons.push((t.text("home-action-retire", None), true, String::new(), 4));
        } else {
            let block = player_actions::termination_block(t, &s.career.world, p);
            buttons.push((t.text("home-action-terminate", None), block.is_none(), block.unwrap_or_default(), 5));
        }
        buttons.push((t.text("teams-tab-career", None), true, String::new(), 1));
    }
    let mut clicked = None;
    for (row, pair) in buttons.chunks(2).enumerate() {
        // the room only between the rows: nothing after the last
        if row > 0 {
            ui.add_space(8.0);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (text, enabled, tip, action) in pair {
                let r = crate::screens::controls::sized_button(ui, text, crate::screens::controls::Kind::Secondary, *enabled, half);
                let r = if !*enabled && !tip.is_empty() { r.on_disabled_hover_text(tip) } else { r };
                if r.clicked() && *enabled {
                    clicked = Some(*action);
                }
            }
        });
    }
    match clicked {
        Some(0) => {
            s.career.national_drop(p);
        }
        Some(1) => s.open_player = Some(p),
        Some(2) => {
            if s.career.world.player(p).listed_for_sale {
                player_actions::unlist(&mut s.career.world, p);
            } else {
                player_actions::apply(s, p, player_actions::PlayerAction::Sell);
            }
        }
        Some(3) => {
            s.contract_state = Some(contract::ContractState::new(&s.career.world, p));
            s.contract_open = true;
        }
        Some(4) => player_actions::apply(s, p, player_actions::PlayerAction::Retire),
        Some(5) => player_actions::apply(s, p, player_actions::PlayerAction::Terminate),
        _ => {}
    }
}

fn squad_table(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) {
    use player_table::{Cell, Column, Row, RowContext, Sort, Standard};
    const LIST: [Standard; 15] = [
        Standard::Position,
        Standard::Marker,
        Standard::Name,
        Standard::Side,
        Standard::Skills,
        Standard::Energy,
        Standard::Salary,
        Standard::Value,
        Standard::Goals,
        Standard::Traits,
        Standard::Age,
        Standard::CareerGoals,
        Standard::Assists,
        Standard::Average,
        Standard::Rating,
    ];
    let list = &LIST;
    let world = &s.career.world;
    // not in the original: no blank column before the position
    let mut columns = player_table::standard_columns(world, list);
    let context = RowContext {
        today: world.today_millis(),
        next_competition: view::next_match(world, s.club).and_then(|m| world.game_match(m).competition).filter(|&c| world.competition(c).kind != 0),
    };
    // not in the original: a national team's squad shows each player's club after his name
    let national = brasfoot_engine::clubs::is_national_team(world, s.club);
    const CLUB_AT: usize = 3;
    if national {
        columns.insert(CLUB_AT, Column::new("squad-column-club", 150.0).ascending());
    }
    let rows: Vec<Row> = listed_squad(world, s.club)
        .into_iter()
        .map(|p| {
            let mut cells = player_table::standard_cells(world, t, p, &context, list);
            if national {
                let club = world.player(p).club.map(|c| widgets::club_name(t, world, c)).unwrap_or_else(|| t.text("squad-no-club", None));
                cells.insert(CLUB_AT, (Cell::Text(club.clone(), theme::MUTED, false), Sort::Text(club)));
            }
            Row { player: p, cells }
        })
        .collect();
    let human_squad = s.career.human_club() == Some(s.club);
    let mut action = None;
    let mut menu = |ui: &mut egui::Ui, p: PlayerId| {
        if let Some(a) = player_actions::context_menu(ui, t, world, p) {
            action = Some((p, a));
        }
    };
    let mut sort = s.squad_sort;
    let out = player_table::Table {
        id: "squad",
        columns: &columns,
        sort: &mut sort,
        current: s.selected_player,
        selection: None,
        context_menu: if human_squad { Some(&mut menu) } else { None },
    }
    .show(ui, t, files, rows);
    s.squad_sort = sort;
    if let Some(p) = out.clicked {
        s.selected_player = Some(p);
        ui.ctx().request_repaint();
    }
    if let Some(p) = out.opened {
        s.open_player = Some(p);
    }
    if let Some((p, a)) = action {
        player_actions::apply(s, p, a);
    }
}

/// `Torcida.dica()`: tooltip for the fan confidence bar on the main screen.
fn fan_tooltip(t: &Translator, world: &brasfoot_model::world::World, config: &brasfoot_systems::config::ModConfig) -> String {
    let conf = brasfoot_systems::fans::confidence(world);
    let members = format::mi(t, brasfoot_systems::fans::monthly_members(world, config));
    let mut lines = vec![
        t.text("fans-tooltip-header", Some(&args([("value", conf.to_string())]))),
        t.text("fans-tooltip-members", Some(&args([("amount", members)]))),
    ];
    let reasons = &world.mods.fans.reasons;
    if !reasons.is_empty() {
        lines.push(String::new());
        lines.push(t.text("fans-tooltip-recent", None));
        for r in reasons.iter().rev().take(6) {
            let effect = if r.change > 0 { format!("+{}", r.change) } else { r.change.to_string() };
            let why = brasfoot_i18n::labels::fan_event(t, &r.why);
            lines.push(t.text("fans-tooltip-reason-line", Some(&args([("effect", effect), ("why", why)]))));
        }
    }
    lines.join("\n")
}
