//! The line-up screen (`a.bz`, "Escalação"): the pitch with its 25 places, the bench (26 to 36)
//! and the players left out (37 on). A player is dragged from one place to another (`bz.H`,
//! rules in `LineupScreen::move_player`) or clicked and then clicked on the place it goes to.
//! The right button on the pitch sets the captain and the set-piece takers (`bz.AW`). The pitch
//! is drawn by the app in the theme instead of `aicons/campo.png`.

use brasfoot_engine::auto_coach::Plan;
use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{ClubId, MatchId, PlayerId};
use brasfoot_model::player::StarLevel;
use brasfoot_model::world::World;
use brasfoot_simulation::human::lineup::{FIRST_BENCH_PLACE, FIRST_SPARE_PLACE, LAST_BENCH_PLACE, LineupScreen};
use eframe::egui::{self, Color32, Rect, Stroke, pos2, vec2};

use crate::career::CareerError;
use crate::game_files::GameFiles;
use crate::glyphs;
use crate::screens::career::CareerScreen;
use crate::screens::menu;
use crate::screens::pitch::{TOKEN, paint_pitch, slot_center};
use crate::screens::pitch as marks;
use crate::screens::widgets::{self, crest};
use crate::{motion, theme, view};
use crate::screens::controls;

/// `aq.rB`: the automatic selection combo.
pub const FORMATION_KEYS: [&str; 14] = [
    "lineup-formation-select",
    "lineup-formation-reset",
    "lineup-formation-541",
    "lineup-formation-532",
    "lineup-formation-451",
    "lineup-formation-442",
    "lineup-formation-442-def",
    "lineup-formation-442-att",
    "lineup-formation-433",
    "lineup-formation-433-def",
    "lineup-formation-352",
    "lineup-formation-343",
    "lineup-formation-4231",
    "lineup-formation-4231-wings",
];
/// `aq.pb`: the pitch's condition (`I.dX()`).
/// The legend under the pitch.
/// The legend's two rows under the pitch.
const LEGEND: f32 = 48.0;
const CONDITION_KEYS: [&str; 4] = ["lineup-pitch-excellent", "lineup-pitch-very-good", "lineup-pitch-bad", "lineup-pitch-poor"];


pub struct LineupState {
    pub lineup: LineupScreen,
    /// A place clicked, waiting for the place it goes to.
    pub selected_slot: Option<usize>,
    /// The index of the formation combo; 0 is "Selecione opção".
    pub selected_formation: usize,
    pub error: Option<String>,
    /// The place a player is being dragged from (`bz.AP`).
    dragging: Option<usize>,
    /// Selected saved-tactic slot (0..3).
    preset_slot: usize,
    /// Editable name for saving a tactical preset.
    preset_name: String,
    /// Not in the original: the automatic coach's last plan, for its forecast.
    plan: Option<Plan>,
    /// Not in the original: a rival's likely line-up, only to look at.
    read_only: bool,
    /// Not in the original: the rival's likely line-up, built the first time it is shown, and
    /// whether it is on screen instead of the human's.
    rival: Option<Box<LineupState>>,
    showing_rival: bool,
    /// Not in the original: the height of the human's tactics panel, the rival's panel takes
    /// the same so the window keeps its size.
    tactics_height: f32,
}

impl LineupState {
    pub fn new(world: &mut World, club: ClubId, next_match: MatchId) -> Self {
        let lineup = LineupScreen::open(world, club, next_match);
        let preset_name = world
            .club(club)
            .saved_lineups
            .first()
            .and_then(|s| s.as_ref())
            .map(|s| s.name.clone())
            .unwrap_or_default();
        let mut state = LineupState {
            lineup,
            selected_slot: None,
            selected_formation: 0,
            error: None,
            dragging: None,
            preset_slot: 0,
            preset_name,
            plan: None,
            read_only: false,
            rival: None,
            showing_rival: false,
            tactics_height: 0.0,
        };
        if world.mods.auto_coach {
            state.coach(world);
        }
        state
    }

    /// Not in the original: a rival's likely line-up for this match, only to look at.
    fn rival_preview(world: &World, rival: ClubId, next_match: MatchId) -> Self {
        let (lineup, formation) = LineupScreen::preview(world, rival, next_match);
        LineupState {
            lineup,
            selected_slot: None,
            selected_formation: formation + 1,
            error: None,
            dragging: None,
            preset_slot: 0,
            preset_name: String::new(),
            plan: None,
            read_only: true,
            rival: None,
            showing_rival: false,
            tactics_height: 0.0,
        }
    }

    /// Not in the original: the automatic coach's plan on the grid and the club's tactic.
    fn coach(&mut self, world: &mut World) {
        self.plan = self.lineup.auto_pick(world);
        if let Some(plan) = &self.plan {
            self.selected_formation = plan.formation + 1;
        }
        self.selected_slot = None;
    }

    /// A press, a drag or a click on a place.
    fn handle(&mut self, slot: usize, response: &egui::Response) {
        if self.read_only {
            return;
        }
        let has_player = self.lineup.grid.get(slot).is_some_and(|p| p.player.is_some());
        if response.drag_started() && has_player {
            self.dragging = Some(slot);
            self.selected_slot = None;
        } else if response.clicked() {
            match self.selected_slot {
                Some(from) if from != slot => {
                    self.lineup.move_player(from, slot);
                    self.selected_slot = None;
                }
                Some(_) => self.selected_slot = None,
                None if has_player => self.selected_slot = Some(slot),
                None => {}
            }
        }
    }
}

/// The places drawn this frame and where, for the drop.
type Targets = Vec<(usize, Rect)>;

pub fn window(s: &mut CareerScreen, state: &mut Option<LineupState>, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(14);
    // the dialog shrinks to the window (motion::dialog); everything inside follows its height
    // the content's size: the frame's margin and border go around it, inside the window
    let screen = ctx.content_rect().size();
    let size = vec2(1180.0, 720.0).min(screen - vec2(64.0, 64.0));
    motion::dialog(ctx, "lineup", open, size, frame, |ui, open| {
        body(s, state, ui, t, files, open);
    });
}

/// The footer's height: the warning line and the two buttons.
const FOOTER: f32 = 40.0;
/// The tactics panel's height (three rows: the fields, the defaults and the automatic coach).
const TACTICS: f32 = 146.0;

fn body(s: &mut CareerScreen, opt_state: &mut Option<LineupState>, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, open: &mut bool) {
    let today_waiting = s.career.human_waiting().is_some();
    // not in the original: the match of the team on screen first (the club or the national team)
    let Some((human_club, next_match)) = s.career.human_waiting_for(s.club).map(|m| (s.club, m)).or_else(|| s.career.human_waiting()).or_else(|| {
        let club = s.career.human_club()?;
        Some((club, view::next_match(&s.career.world, club)?))
    }) else {
        *open = false;
        return;
    };
    if opt_state.as_ref().is_none_or(|st| st.lineup.club != human_club || st.lineup.game_match != next_match) {
        *opt_state = Some(LineupState::new(&mut s.career.world, human_club, next_match));
    }
    let Some(state) = opt_state.as_mut() else { return };

    let starters = state.lineup.starters();
    let close = widgets::dialog_title_with(ui, files, Some(glyphs::LINEUP), &t.text("lineup-title", None), |ui| {
        ui.add_space(8.0);
        let color = if starters == 11 { theme::GOOD } else { theme::WARN };
        egui::Frame::new().fill(color.gamma_multiply(0.18)).corner_radius(10).inner_margin(egui::Margin::symmetric(8, 2)).show(ui, |ui| {
            ui.label(egui::RichText::new(t.text("lineup-starters-count", Some(&args([("count", starters)])))).font(theme::bold(12.0)).color(color));
        });
        ui.add_space(18.0);
        if match_info(ui, t, files, &s.career.world, human_club, next_match, state.showing_rival) {
            state.showing_rival = !state.showing_rival;
        }
    });
    // not in the original: the rival's likely line-up, built when first shown
    if state.showing_rival && state.rival.is_none() {
        let g = s.career.world.game_match(next_match);
        if let Some(rival) = if g.home == Some(human_club) { g.away } else { g.home } {
            state.rival = Some(Box::new(LineupState::rival_preview(&s.career.world, rival, next_match)));
        } else {
            state.showing_rival = false;
        }
    }
    if close {
        state.lineup.save_draft(&mut s.career.world);
        *open = false;
    }

    let mut targets: Targets = Vec::new();
    let mut play = false;
    let gap = 12.0;
    let height = (ui.available_height() - FOOTER - gap).max(240.0);
    // the pitch at the original's 2:3, leaving the squad at least 520 wide
    let pitch_width = ((height - LEGEND) * 2.0 / 3.0).min(ui.available_width() - 520.0 - gap).max(220.0);
    let pitch_size = vec2(pitch_width, pitch_width * 1.5);
    let showing_rival = state.showing_rival;
    let mut back_to_mine = false;
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(pitch_size.x);
            ui.add_space(((height - LEGEND - pitch_size.y) / 2.0).max(0.0));
            if showing_rival && let Some(rival) = state.rival.as_deref_mut() {
                let mut none = Vec::new();
                pitch(rival, ui, t, &s.career.world, &mut none, pitch_size);
                ui.add_space(6.0);
                super::pitch::legend(ui, t, true);
                return;
            }
            // bz.u, x, v: ah.k(), ah.j(), ah.n() at once, as the original
            if let Some((which, p)) = pitch(state, ui, t, &s.career.world, &mut targets, pitch_size) {
                let club = s.career.world.club_mut(human_club);
                match which {
                    0 => club.free_kick_taker = Some(p),
                    1 => club.captain = Some(p),
                    _ => club.corner_taker = Some(p),
                }
            }
            ui.add_space(6.0);
            super::pitch::legend(ui, t, true);
        });
        ui.add_space(gap);
        ui.vertical(|ui| {
            ui.set_width(ui.available_width());
            if showing_rival && let Some(rival) = state.rival.as_deref_mut() {
                let mut none = Vec::new();
                squad(rival, ui, t, files, &s.career.world, &mut none, height - TACTICS - 10.0);
                ui.add_space(10.0);
                back_to_mine = rival_panel(rival, state.plan.as_ref(), state.tactics_height, ui, t, &s.career.world);
                return;
            }
            squad(state, ui, t, files, &s.career.world, &mut targets, height - TACTICS - 10.0);
            ui.add_space(10.0);
            state.tactics_height = tactics(state, ui, t, &mut s.career.world);
        });
    });
    if back_to_mine {
        state.showing_rival = false;
    }
    ui.add_space(gap);
    ui.horizontal(|ui| {
        ui.set_height(FOOTER - 4.0);
        // one line of warning instead of a box: the error first, else a squad short of eleven
        let warning = state.error.clone().or_else(|| (state.lineup.available.len() < 11).then(|| short_squad(state, t, &s.career.world, human_club)));
        if let Some(text) = warning {
            ui.label(egui::RichText::new(text).font(theme::bold(12.0)).color(theme::TEXT_RED));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            play = controls::button(ui, &t.text("lineup-button-play", None), controls::Kind::Primary, true).clicked();
            ui.add_space(8.0);
            if controls::button(ui, &t.text("lineup-button-back", None), controls::Kind::Secondary, true).clicked() {
                state.lineup.save_draft(&mut s.career.world);
                *open = false;
            }
        });
    });
    drop_dragged(state, ui, t, &s.career.world, &targets);
    // bz: the space bar plays, like the button
    if ui.input(|i| i.key_pressed(egui::Key::Space)) {
        play = true;
    }

    if play {
        match state.lineup.confirm(&mut s.career.world) {
            Ok(()) => {
                state.error = None;
                if !today_waiting {
                    *open = false;
                    *opt_state = None;
                } else if let Some((other, _)) = s.career.human_waiting() {
                    // not in the original: his other team also plays today; its line-up is
                    // picked from its own menu
                    *open = false;
                    *opt_state = None;
                    let text = s.other_team_text(t, "play-pick-other", other, None);
                    s.warn_team(text);
                } else {
                    *open = false;
                    *opt_state = None;
                    match s.career.start_live_round() {
                        Ok(lr) => {
                            s.round_state = Some(crate::screens::round::RoundState::new(lr));
                            s.round_open = true;
                        }
                        Err(CareerError::NotPortedYet(what)) => s.status = Some((what, theme::WARN)),
                        Err(CareerError::Read(e)) => s.status = Some((e, theme::BAD)),
                    }
                }
            }
            Err(_) => state.error = Some(t.text("lineup-error-eleven", None)),
        }
    }
}

/// Fewer than eleven can play: how many and why the rest cannot.
fn short_squad(state: &LineupState, t: &Translator, world: &World, club: ClubId) -> String {
    let today = world.today_millis();
    let (mut expired, mut injured, mut suspended) = (0usize, 0usize, 0usize);
    for &p in &world.club(club).squad {
        if state.lineup.available.contains(&p) {
            continue;
        }
        let pl = world.player(p);
        if pl.is_injured(today) {
            injured += 1;
        } else if pl.contract_until < today {
            expired += 1;
        } else {
            suspended += 1;
        }
    }
    t.text(
        "lineup-warn-short-squad",
        Some(&args([
            ("available", state.lineup.available.len().to_string()),
            ("expired", expired.to_string()),
            ("injured", injured.to_string()),
            ("suspended", suspended.to_string()),
        ])),
    )
}

/// Not in the original: the players on the pitch now.
fn on_pitch(state: &LineupState) -> Vec<PlayerId> {
    state.lineup.grid[1..=25].iter().filter_map(|place| place.player).collect()
}

/// Not in the original: what a player gains in this match over his Overall `base`, in points:
/// the stars of his position on the pitch with him (a player off it as if he came on), then the
/// bonus promised for a win on top. (stars, bonus).
fn lift(world: &World, state: &LineupState, pitch: &[PlayerId], p: PlayerId, base: i32) -> (i32, i32) {
    let club = state.lineup.club;
    if !world.club(club).human {
        return (0, 0);
    }
    let stars = if pitch.contains(&p) {
        brasfoot_engine::stars::bonus_among(world, pitch, p)
    } else {
        brasfoot_engine::stars::bonus_among(world, &[pitch, &[p]].concat(), p)
    };
    let boost = brasfoot_engine::incentive::BOOST[brasfoot_engine::incentive::level(world, club)];
    let total = ((base + stars) as f64 * (1.0 + boost)).round() as i32 - base;
    (stars, total - stars)
}

/// Not in the original: the player's cards in the match's competition, (yellow, red); none in a
/// friendly, where they don't count.
fn cards(world: &World, m: MatchId, p: PlayerId) -> (i32, i32) {
    let Some(c) = world.game_match(m).competition else { return (0, 0) };
    if world.competition(c).kind == 0 {
        return (0, 0);
    }
    world.player(p).competition_stats.iter().find(|h| h.competition_id == Some(c)).map_or((0, 0), |h| (h.yellow_cards, h.red_cards))
}

/// Not in the original: the tooltip's lines on the match: what lifts him and his cards.
fn match_tip(ui: &mut egui::Ui, t: &Translator, world: &World, state: &LineupState, pitch: &[PlayerId], p: PlayerId) {
    let base = brasfoot_engine::tactics::best_value(world, p);
    let (stars, bonus) = lift(world, state, pitch, p, base);
    if stars + bonus > 0 {
        let mut parts = Vec::new();
        if stars > 0 {
            parts.push(t.text("lineup-tip-part-stars", Some(&args([("value", stars)]))));
        }
        if bonus > 0 {
            parts.push(t.text("lineup-tip-part-incentive", Some(&args([("value", bonus)]))));
        }
        let text = t.text("lineup-tip-buff", Some(&args([("base", base.to_string()), ("buff", (stars + bonus).to_string()), ("parts", parts.join(", "))])));
        ui.label(egui::RichText::new(text).font(theme::bold(12.0)).color(theme::GOOD));
    }
    if let Some(&(_, why)) = state.plan.as_ref().and_then(|plan| plan.spared.iter().find(|(q, _)| *q == p)) {
        ui.label(egui::RichText::new(spared_text(t, world, p, why)).font(theme::bold(11.0)).color(theme::STAR));
    }
    match cards(world, state.lineup.game_match, p).0 {
        1 => ui.label(egui::RichText::new(t.text("lineup-tip-yellow-1", None)).font(theme::regular(11.0)).color(theme::STAR)),
        n if n >= 2 => ui.label(egui::RichText::new(t.text("lineup-tip-yellow-2", None)).font(theme::bold(11.0)).color(theme::STAR)),
        _ => return,
    };
}

/// The dragged player follows the pointer; on release it goes to the place under it.
fn drop_dragged(state: &mut LineupState, ui: &egui::Ui, t: &Translator, world: &World, targets: &Targets) {
    let Some(from) = state.dragging else { return };
    let (pointer, down, released) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down(), i.pointer.any_released()));
    if let Some(pos) = pointer
        && down
        && let Some(p) = state.lineup.grid.get(from).and_then(|place| place.player)
    {
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("lineup-drag")));
        painter.circle_filled(pos + vec2(0.0, 3.0), TOKEN + 2.0, Color32::from_black_alpha(90));
        super::pitch::player_token(&painter, t, world, p, pos, true, true, false);
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
    if released || !down {
        if let Some(pos) = pointer
            && let Some(&(to, _)) = targets.iter().find(|(_, r)| r.contains(pos))
            && to != from
        {
            state.lineup.move_player(from, to);
        }
        state.dragging = None;
    }
}

/// The pitch, its lines and the 25 places. Returns a role picked in the right button's menu:
/// 0 free kicks, 1 captain, 2 corners, and the player.
fn pitch(state: &mut LineupState, ui: &mut egui::Ui, t: &Translator, world: &World, targets: &mut Targets, size: egui::Vec2) -> Option<(usize, PlayerId)> {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    paint_pitch(ui.painter(), rect);
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let club = world.club(state.lineup.club);
    let (captain, free_kicks, corners) = (club.captain, club.free_kick_taker, club.corner_taker);
    let dragging_on_pitch = state.dragging.is_some_and(|d| (2..=25).contains(&d));
    // not in the original: the stars on the pitch lift their line, shown next to the Overall
    let on_pitch = on_pitch(state);
    // drawn after every player, so a neighbour doesn't cover them
    let mut buffs = Vec::new();
    let mut set = None;
    for slot in 1..=25 {
        let center = slot_center(rect, slot);
        let area = Rect::from_center_size(center, vec2(64.0, 52.0));
        targets.push((slot, area));
        let response = ui.interact(area, ui.make_persistent_id(("lineup-place", slot)), egui::Sense::click_and_drag());
        state.handle(slot, &response);
        let place = state.lineup.grid[slot];
        let hovered_target = state.dragging.is_some() && pointer.is_some_and(|p| area.contains(p));
        let painter = ui.painter();
        match place.player {
            Some(p) if state.dragging != Some(slot) => {
                let selected = state.selected_slot == Some(slot) || hovered_target;
                let x = world.player(p);
                let overall = brasfoot_engine::tactics::best_value(world, p);
                let tag = widgets::role_short(t, brasfoot_engine::tactics::role(world, p));
                // not in the original: "70 +10", the star as a ring around the disc and the
                // yellow cards
                marks::star_ring(painter, center, x.star_level());
                super::pitch::token_with_lead(painter, center, x.position, overall, Some(x.fitness), &x.name, Some(&tag), selected, captain == Some(p), 0.0);
                let (stars, bonus) = lift(world, state, &on_pitch, p, overall);
                if stars + bonus > 0 {
                    // up right, after the captain's badge
                    let left = center.x + if captain == Some(p) { TOKEN + 4.0 } else { TOKEN * 0.55 };
                    buffs.push((left, center.y - TOKEN * 0.75, stars + bonus));
                }
                let yellow = cards(world, state.lineup.game_match, p).0;
                marks::cards(ui.painter(), center + vec2(-TOKEN * 0.95, TOKEN * 0.55), yellow, theme::STAR, vec2(7.0, 10.0));
                if response.hovered() && state.dragging.is_none() && !state.read_only {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
                let response = if state.dragging.is_none() {
                    let is_cap = captain == Some(p);
                    let is_fk = free_kicks == Some(p);
                    let is_ck = corners == Some(p);
                    response.on_hover_ui(|ui| {
                        super::pitch::player_tooltip(ui, t, world, p);
                        match_tip(ui, t, world, state, &on_pitch, p);
                        let mut roles = Vec::new();
                        if is_cap {
                            roles.push(t.text("lineup-context-captain", None));
                        }
                        if is_fk {
                            roles.push(t.text("lineup-context-free-kick", None));
                        }
                        if is_ck {
                            roles.push(t.text("lineup-context-corner", None));
                        }
                        if !roles.is_empty() {
                            ui.label(egui::RichText::new(roles.join(" · ")).font(theme::bold(11.0)).color(theme::STAR));
                        }
                    })
                } else {
                    response
                };
                // bz.AW: the right button's menu
                if state.read_only {
                    continue;
                }
                response.context_menu(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (key, which, current) in [
                        ("lineup-context-free-kick", 0, free_kicks),
                        ("lineup-context-captain", 1, captain),
                        ("lineup-context-corner", 2, corners),
                    ] {
                        let text = t.text(key, None);
                        let text = if current == Some(p) { t.text("lineup-context-current", Some(&args([("what", text)]))) } else { text };
                        if widgets::menu_entry(ui, &text, true, "") {
                            set = Some((which, p));
                            ui.close();
                        }
                    }
                });
            }
            Some(_) => {}
            None => {
                if place.shirt {
                    painter.circle_filled(center, TOKEN - 2.0, Color32::from_white_alpha(18));
                    painter.circle_stroke(center, TOKEN - 2.0, Stroke::new(1.5, Color32::from_white_alpha(if hovered_target { 220 } else { 90 })));
                } else if dragging_on_pitch {
                    painter.circle_filled(center, if hovered_target { 9.0 } else { 4.0 }, Color32::from_white_alpha(if hovered_target { 200 } else { 70 }));
                }
            }
        }
    }
    for (left, y, buff) in buffs {
        marks::buff_tag(ui.painter(), left, y, buff, 9.5);
    }
    set
}

/// The room on a row's right for what the match adds to the Overall ("+10").
const BUFF_ROOM: f32 = 28.0;

/// A row of the bench or of the list: position, star, name, yellow cards, energy and strength
/// with what the match adds to it.
#[allow(clippy::too_many_arguments)]
fn player_row(ui: &egui::Ui, t: &Translator, files: &GameFiles, world: &World, state: &LineupState, pitch: &[PlayerId], slot: usize, rect: Rect, response: &egui::Response, hovered_target: bool) {
    let place = state.lineup.grid[slot];
    let hover = motion::toward(ui.ctx(), response.id, response.hovered() && state.dragging.is_none(), motion::HOVER);
    let selected = state.selected_slot == Some(slot) || hovered_target;
    let fill = if selected { theme::SELECTION } else { motion::mix(theme::CARD, theme::HOVER, hover) };
    let painter = ui.painter_at(rect);
    match place.player {
        Some(p) if state.dragging != Some(slot) => {
            painter.rect_filled(rect, 6.0, fill);
            let x = world.player(p);
            widgets::paint_position_badge(&painter, t, pos2(rect.left() + 16.0, rect.center().y), x.position);
            let right = rect.right() - 8.0;
            let overall = brasfoot_engine::tactics::best_value(world, p);
            // not in the original: "70 +10", what the stars and the bonus add in this match
            let (stars, bonus) = lift(world, state, pitch, p, overall);
            if stars + bonus > 0 {
                marks::buff_tag(&painter, right - BUFF_ROOM + 3.0, rect.center().y, stars + bonus, 10.0);
            }
            let number = right - BUFF_ROOM;
            painter.text(pos2(number, rect.center().y), egui::Align2::RIGHT_CENTER, overall.to_string(), theme::bold(12.0), theme::rating_color(overall));
            let energy = Rect::from_min_size(pos2(number - 64.0, rect.center().y - 3.0), vec2(42.0, 6.0));
            painter.rect_filled(energy, 3.0, theme::HEADER);
            painter.rect_filled(Rect::from_min_size(energy.min, vec2(energy.width() * x.fitness.clamp(0, 100) as f32 / 100.0, energy.height())), 3.0, theme::energy_color(x.fitness));
            let mut name_left = rect.left() + 32.0;
            if x.star_level() != StarLevel::None {
                widgets::paint_star(ui, files, Rect::from_min_size(pos2(name_left, rect.center().y - 7.0), vec2(14.0, 14.0)), x.star_level());
                name_left += 17.0;
            }
            let cups = widgets::world_cups(world, p);
            if cups > 0 {
                widgets::paint_world_cup(&painter, Rect::from_min_size(pos2(name_left, rect.center().y - 7.0), vec2(14.0, 14.0)), cups);
                name_left += 16.0;
            }
            let yellow = cards(world, state.lineup.game_match, p).0;
            let mut name_right = energy.left() - 6.0;
            if yellow > 0 {
                name_right -= 8.0 + 4.0 * yellow.min(3) as f32;
                marks::cards(&painter, pos2(name_right + 6.0, rect.center().y), yellow, theme::STAR, vec2(8.0, 11.0));
            }
            let name_room = Rect::from_x_y_ranges(name_left..=name_right - 2.0, rect.y_range());
            ui.painter().with_clip_rect(name_room).text(pos2(name_room.left(), rect.center().y), egui::Align2::LEFT_CENTER, &x.name, theme::regular(12.0), theme::TEXT);
            if response.hovered() && state.dragging.is_none() {
                if !state.read_only {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                }
                egui::Tooltip::for_widget(response).show(|ui| {
                    super::pitch::player_tooltip(ui, t, world, p);
                    match_tip(ui, t, world, state, pitch, p);
                });
            }
        }
        _ => {
            let stroke = Stroke::new(1.0, if hovered_target { theme::ACCENT } else { theme::BORDER });
            painter.rect_stroke(rect.shrink(0.5), 6.0, stroke, egui::StrokeKind::Inside);
            if place.shirt {
                painter.text(rect.center(), egui::Align2::CENTER_CENTER, t.text("lineup-bench-empty", None), theme::regular(11.0), theme::MUTED);
            }
        }
    }
}

/// The bench (places 26 to 36, `bz`) and the players left out (`bz.AB`, places from 37 on), in
/// two columns in one panel that scrolls, with the ones who cannot play under them.
fn squad(state: &mut LineupState, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, targets: &mut Targets, height: f32) {
    menu::panel().inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let pointer = ui.input(|i| i.pointer.latest_pos());
        egui::ScrollArea::vertical().id_salt("lineup-squad").max_height(height - 24.0).min_scrolled_height(height - 24.0).auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 4.0);
            let clip = ui.clip_rect();
            let width = (ui.available_width() - 8.0) / 2.0;
            let on_bench = state.lineup.grid[FIRST_BENCH_PLACE..=LAST_BENCH_PLACE].iter().filter(|p| p.player.is_some()).count();
            section(ui, &t.text("lineup-bench-title", None), &format!("{on_bench}/{}", LAST_BENCH_PLACE - FIRST_BENCH_PLACE + 1));
            slot_rows(ui, t, files, world, state, (FIRST_BENCH_PLACE..=LAST_BENCH_PLACE).collect(), targets, width, clip, pointer);
            let spares: Vec<usize> = (FIRST_SPARE_PLACE..state.lineup.grid.len()).filter(|&slot| state.lineup.grid[slot].player.is_some()).collect();
            ui.add_space(10.0);
            section(ui, &t.text("lineup-available-title", None), &spares.len().to_string());
            slot_rows(ui, t, files, world, state, spares, targets, width, clip, pointer);
            // not in the original, where they are a line of text: rows with the injury or the
            // card that keeps them out
            let unavailable: Vec<PlayerId> = world.club(state.lineup.club).squad.iter().copied().filter(|p| !state.lineup.available.contains(p)).collect();
            if !unavailable.is_empty() {
                ui.add_space(10.0);
                section(ui, &t.text("lineup-unavailable-title", None), &unavailable.len().to_string());
                for pair in unavailable.chunks(2) {
                    ui.horizontal(|ui| {
                        for &p in pair {
                            out_row(ui, t, files, world, state, p, width);
                        }
                    });
                }
            }
        });
    });
}

/// Not in the original: a row of a player who can't play this match, with why.
fn out_row(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, state: &LineupState, p: PlayerId, width: f32) {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, theme::CARD.gamma_multiply(0.55));
    let x = world.player(p);
    widgets::paint_position_badge(&painter, t, pos2(rect.left() + 16.0, rect.center().y), x.position);
    let mut name_left = rect.left() + 32.0;
    if x.star_level() != StarLevel::None {
        widgets::paint_star(ui, files, Rect::from_min_size(pos2(name_left, rect.center().y - 7.0), vec2(14.0, 14.0)), x.star_level());
        name_left += 17.0;
    }
    let cups = widgets::world_cups(world, p);
    if cups > 0 {
        widgets::paint_world_cup(&painter, Rect::from_min_size(pos2(name_left, rect.center().y - 7.0), vec2(14.0, 14.0)), cups);
        name_left += 16.0;
    }
    let injured = x.is_injured(world.today_millis());
    let (yellow, red) = cards(world, state.lineup.game_match, p);
    let reason = t.text(if injured { "lineup-reason-injured" } else { "lineup-reason-suspended" }, None);
    let galley = painter.layout_no_wrap(reason, theme::regular(11.0), theme::MUTED);
    let text_left = rect.right() - 10.0 - galley.size().x;
    painter.galley(pos2(text_left, rect.center().y - galley.size().y / 2.0), galley, theme::MUTED);
    let mark = pos2(text_left - 12.0, rect.center().y);
    if injured {
        if let Some(icon) = files.jar_image(ui.ctx(), "aicons/icontusao.png") {
            egui::Image::new(icon).paint_at(ui, Rect::from_center_size(mark, vec2(14.0, 14.0)));
        }
    } else if red > 0 {
        marks::cards(&painter, mark, 1, theme::BAD, vec2(8.0, 11.0));
    } else if yellow > 0 {
        marks::cards(&painter, mark - vec2(8.0, 0.0), yellow, theme::STAR, vec2(8.0, 11.0));
    }
    let name_room = Rect::from_x_y_ranges(name_left..=mark.x - 20.0, rect.y_range());
    ui.painter().with_clip_rect(name_room).text(pos2(name_room.left(), rect.center().y), egui::Align2::LEFT_CENTER, &x.name, theme::regular(12.0), theme::MUTED);
    response.on_hover_ui(|ui| super::pitch::player_tooltip(ui, t, world, p));
}

/// Places in rows of two.
#[allow(clippy::too_many_arguments)]
fn slot_rows(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, state: &mut LineupState, slots: Vec<usize>, targets: &mut Targets, width: f32, clip: Rect, pointer: Option<egui::Pos2>) {
    let pitch = on_pitch(state);
    for pair in slots.chunks(2) {
        ui.horizontal(|ui| {
            for &slot in pair {
                let (rect, response) = ui.allocate_exact_size(vec2(width, 28.0), egui::Sense::click_and_drag());
                let visible = rect.intersect(clip);
                targets.push((slot, visible));
                state.handle(slot, &response);
                let hovered_target = state.dragging.is_some() && pointer.is_some_and(|p| visible.contains(p));
                player_row(ui, t, files, world, state, &pitch, slot, rect, &response, hovered_target);
            }
        });
    }
}

/// A section's title in the squad panel, its count on the right.
fn section(ui: &mut egui::Ui, title: &str, count: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(title).font(theme::bold(13.0)).color(theme::TEXT));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(count).font(theme::bold(12.0)).color(theme::MUTED));
        });
    });
    ui.add_space(2.0);
}

/// The automatic selection, the style, the marking and where to attack (`bz.vd`), then the
/// default line-up and the saved tactics.
/// Returns the panel's height.
fn tactics(state: &mut LineupState, ui: &mut egui::Ui, t: &Translator, world: &mut World) -> f32 {
    let club = state.lineup.club;
    menu::panel().inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_top(|ui| {
            // four columns: the selection here, three combos (each followed by 8 of space)
            let width = ((ui.available_width() - 4.0 * 8.0) / 4.0).clamp(100.0, 180.0);
            ui.vertical(|ui| {
                ui.set_width(width);
                menu::field_label(ui, &t.text("lineup-auto-selection", None));
                let mut picked = None;
                let mut coach = false;
                egui::ComboBox::from_id_salt("lineup-formation").width(width - 8.0).height(420.0).selected_text(t.text(FORMATION_KEYS[state.selected_formation], None)).show_ui(ui, |ui| {
                    // not in the original: the automatic coach's pick, once
                    if ui.selectable_label(false, t.text("lineup-formation-auto", None)).clicked() {
                        coach = true;
                    }
                    for (i, key) in FORMATION_KEYS.iter().enumerate().skip(1) {
                        if ui.selectable_label(state.selected_formation == i, t.text(key, None)).clicked() {
                            picked = Some(i);
                        }
                    }
                });
                // bz.bR: cU(index - 1), 0 being "Resetar tudo"
                if let Some(i) = picked {
                    state.selected_formation = i;
                    state.lineup.pick_formation(world, i - 1);
                    state.selected_slot = None;
                    state.plan = None;
                }
                if coach {
                    state.coach(world);
                }
            });
            ui.add_space(8.0);
            // bz.bS, bT, bU; with the automatic coach on, his
            let automatic = world.mods.auto_coach;
            let combos = ui.add_enabled_ui(!automatic, |ui| widgets::tactics_combos(ui, t, "lineup-tactics", &mut world.club_mut(club).tactics)).response;
            if automatic {
                combos.on_disabled_hover_text(t.text("coach-tactics-locked", None));
            }
        });
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let mut default = world.game.flag_bd;
            if menu::check(ui, default, true).clicked() {
                default = !default;
            }
            ui.label(egui::RichText::new(t.text("lineup-default-checkbox", None)).size(12.0));
            // bz.bE: c.a.SR.f(selected)
            world.game.flag_bd = default;
            ui.add_space(16.0);
            saved_presets_row(state, ui, t, world);
        });
        ui.add_space(8.0);
        coach_row(state, ui, t, world);
        ui.add_space(8.0);
        incentive_row(state, ui, t, world);
    })
    .response
    .rect
    .height()
}

/// Not in the original: the bonus promised for winning ("bicho"), for this match and the next
/// ones until changed, its gain on the pitch and what a win costs.
fn incentive_row(state: &LineupState, ui: &mut egui::Ui, t: &Translator, world: &mut World) {
    use brasfoot_engine::incentive;
    let club = state.lineup.club;
    // a national team pays no bonus: only the human's club
    if world.game.human_coaches.iter().all(|&c| world.coach(c).club_id != Some(club)) {
        return;
    }
    let level = incentive::level(world, club);
    // not in the original: no bonus repeats in two matches in a row
    let cap = incentive::cap(world, club);
    let mut picked = None;
    let names = ["lineup-incentive-none", "lineup-incentive-normal", "lineup-incentive-double", "lineup-incentive-triple"].map(|k| t.text(k, None));
    ui.horizontal(|ui| {
        let percent = (incentive::COST[level.max(1)] * 100.0).round() as i64;
        let tip = t.text("lineup-incentive-tip", Some(&args([("percent", percent)])));
        ui.label(egui::RichText::new(t.text("lineup-incentive", None)).font(theme::bold(12.0))).on_hover_text(&tip);
        ui.add_space(8.0);
        let capped_tip = t.text("lineup-incentive-capped-tip", None);
        picked = controls::segmented_upto(ui, &names, level, cap, &capped_tip);
    });
    // on a line of its own, always there, so picking a level doesn't widen or grow the window
    let text = if level > 0 {
        let boost = (incentive::BOOST[level] * 100.0).round() as i64;
        let tiring = (incentive::TIRING[level] * 1000.0).round() / 10.0;
        let cost = crate::format::money(t, incentive::cost(world, club, level));
        t.text("lineup-incentive-terms", Some(&args([("boost", boost.to_string()), ("cost", cost), ("tiring", crate::format::decimal(t, tiring, 1))])))
    } else {
        t.text("lineup-incentive-off", None)
    };
    let text = if cap + 1 < names.len() {
        let last = world.mods.incentive_last.as_ref().map_or(0, |l| l.level).min(names.len() - 1);
        let a = args([("last", names[last].clone()), ("max", names[cap].clone())]);
        format!("{text} {}", t.text("lineup-incentive-capped", Some(&a)))
    } else {
        text
    };
    ui.label(egui::RichText::new(text).font(theme::regular(12.0)).color(theme::MUTED));
    if let Some(level) = picked {
        incentive::promise(world, club, level);
    }
}

/// Not in the original: the automatic coach's switch and, once he picked, what he expects.
fn coach_row(state: &mut LineupState, ui: &mut egui::Ui, t: &Translator, world: &mut World) {
    // not in the original: only in a career that lets the automatic coach be used
    if !world.mods.auto_coach_allowed {
        return;
    }
    ui.horizontal(|ui| {
        let mut on = world.mods.auto_coach;
        let tip = t.text("coach-auto-tip", None);
        if menu::check(ui, on, true).on_hover_text(&tip).clicked() {
            on = !on;
        }
        let label = ui.add(egui::Label::new(egui::RichText::new(t.text("coach-auto", None)).font(theme::bold(12.0))).sense(egui::Sense::click())).on_hover_text(&tip);
        if label.clicked() {
            on = !on;
        }
        if on != world.mods.auto_coach {
            world.mods.auto_coach = on;
            if on {
                state.coach(world);
            }
        }
        let Some(plan) = state.plan.as_ref() else { return };
        let g = world.game_match(state.lineup.game_match);
        let Some(rival) = (if g.home == Some(state.lineup.club) { g.away } else { g.home }) else { return };
        let percent = |x: f64| (x * 100.0).round() as i64;
        let mut a = brasfoot_i18n::Args::new();
        a.set("club", widgets::club_name(t, world, rival));
        a.set("style", plan.rival_tactic[0]);
        a.set("win", percent(plan.forecast.win));
        a.set("draw", percent(plan.forecast.draw));
        a.set("loss", percent(plan.forecast.loss));
        let text = t.text("coach-forecast", Some(&a));
        ui.add_space(16.0);
        if !plan.spared.is_empty() {
            // not in the original: who he spared, the reasons under the mouse
            let names: Vec<String> = plan.spared.iter().map(|&(p, why)| spared_text(t, world, p, why)).collect();
            let label = t.text("coach-spared", Some(&args([("count", plan.spared.len().to_string())])));
            ui.add(egui::Label::new(egui::RichText::new(label).font(theme::bold(12.0)).color(theme::STAR)).sense(egui::Sense::hover())).on_hover_text(names.join("\n"));
            ui.add_space(8.0);
        }
        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::regular(12.0)).color(theme::MUTED)).truncate());
    });
}

/// Not in the original: a player the automatic coach spared, and why.
fn spared_text(t: &Translator, world: &World, p: PlayerId, why: brasfoot_engine::auto_coach::Spared) -> String {
    let x = world.player(p);
    match why {
        brasfoot_engine::auto_coach::Spared::Tired => t.text("coach-spared-tired", Some(&args([("name", x.name.clone()), ("energy", x.fitness.to_string())]))),
        brasfoot_engine::auto_coach::Spared::Booked => t.text("coach-spared-booked", Some(&args([("name", x.name.clone())]))),
    }
}

fn saved_presets_row(state: &mut LineupState, ui: &mut egui::Ui, t: &Translator, world: &mut World) {
    const PRESET_SLOTS: usize = 3;
    let club = state.lineup.club;
    let slot_label = |world: &World, i: usize| -> String {
        match world.club(club).saved_lineups.get(i).and_then(|s| s.as_ref()) {
            Some(saved) if !saved.name.trim().is_empty() => format!("{} - {}", i + 1, saved.name),
            Some(_) => t.text("lineup-saved-default-name", Some(&args([("number", (i + 1).to_string())]))),
            None => t.text("lineup-saved-slot-empty", Some(&args([("number", (i + 1).to_string())]))),
        }
    };
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(t.text("lineup-saved-tactics", None)).font(theme::bold(12.0)).color(theme::MUTED));
        let mut picked_slot = None;
        egui::ComboBox::from_id_salt("lineup-preset")
            .width(150.0)
            .selected_text(slot_label(world, state.preset_slot))
            .show_ui(ui, |ui| {
                for i in 0..PRESET_SLOTS {
                    if ui.selectable_label(state.preset_slot == i, slot_label(world, i)).clicked() {
                        picked_slot = Some(i);
                    }
                }
            });
        if let Some(i) = picked_slot {
            state.preset_slot = i;
            state.preset_name = world
                .club(club)
                .saved_lineups
                .get(i)
                .and_then(|s| s.as_ref())
                .map(|s| s.name.clone())
                .unwrap_or_default();
        }
        ui.add(
            egui::TextEdit::singleline(&mut state.preset_name)
                .desired_width(110.0)
                .hint_text(t.text("lineup-saved-default-name", Some(&args([("number", (state.preset_slot + 1).to_string())]))))
                .font(theme::regular(12.0)),
        );
        let has_saved = world.club(club).saved_lineups.get(state.preset_slot).is_some_and(|s| s.is_some());
        if controls::compact_button(ui, &t.text("lineup-saved-load", None), controls::Kind::Secondary, has_saved).clicked()
            && state.lineup.load_preset(world, state.preset_slot)
        {
            state.selected_slot = None;
            state.error = None;
        }
        if controls::compact_button(ui, &t.text("lineup-saved-save", None), controls::Kind::Primary, true).clicked() {
            let trimmed = state.preset_name.trim().to_owned();
            let name = if trimmed.is_empty() {
                t.text("lineup-saved-default-name", Some(&args([("number", (state.preset_slot + 1).to_string())])))
            } else {
                trimmed
            };
            state.lineup.save_preset(world, state.preset_slot, name.clone());
            state.preset_name = name;
        }
    });
}

/// `bz.we`: the opponent and the pitch's condition, in the title's row. Not in the original:
/// the opponent is a button that shows its likely line-up (or the human's again); true when
/// clicked.
fn match_info(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, club: ClubId, m: MatchId, showing_rival: bool) -> bool {
    let g = world.game_match(m);
    let opponent = if g.home == Some(club) { g.away } else { g.home };
    let mut clicked = false;
    if let Some(o) = opponent {
        ui.label(egui::RichText::new(t.text("lineup-opponent-label", None)).font(theme::regular(12.0)).color(theme::MUTED));
        let fill = if showing_rival { theme::SELECTION } else { theme::CARD };
        let response = egui::Frame::new()
            .fill(fill)
            .stroke(Stroke::new(1.0, if showing_rival { theme::ACCENT } else { theme::BORDER }))
            .corner_radius(8)
            .inner_margin(egui::Margin::symmetric(8, 2))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    crest(ui, files, world, o, 20.0);
                    ui.label(egui::RichText::new(widgets::club_name(t, world, o)).font(theme::bold(13.0)).color(theme::TEXT));
                    widgets::icon_glyph(ui, glyphs::LINEUP, 13.0, theme::ACCENT);
                });
            })
            .response
            .interact(egui::Sense::click());
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let tip = if showing_rival { "lineup-rival-back-tip" } else { "lineup-rival-show-tip" };
        clicked = response.on_hover_text(t.text(tip, None)).clicked();
        ui.add_space(14.0);
    }
    let condition = g.stadium_condition.clamp(0, 3) as usize;
    let color = [theme::GOOD, theme::GOOD, theme::WARN, theme::BAD][condition];
    ui.label(egui::RichText::new(t.text("lineup-pitch-condition", None)).font(theme::regular(12.0)).color(theme::MUTED));
    ui.label(egui::RichText::new(t.text(CONDITION_KEYS[condition], None)).font(theme::bold(13.0)).color(color));
    clicked
}

/// Not in the original: under the rival's likely line-up, what it is with the way back, and the
/// formation and tactic he is expected to play (the automatic coach's forecast, else his last
/// one), laid out as the human's own panel and as tall. True when the human goes back to his
/// own line-up.
fn rival_panel(rival: &LineupState, plan: Option<&Plan>, height: f32, ui: &mut egui::Ui, t: &Translator, world: &World) -> bool {
    let club = rival.lineup.club;
    let mut back = false;
    menu::panel().inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // the frame adds its margins (12 a side) and its stroke (1 a side)
        ui.set_min_height((height - 26.0).max(0.0));
        ui.horizontal(|ui| {
            let name = widgets::club_name(t, world, club);
            ui.label(egui::RichText::new(t.text("lineup-rival-title", Some(&args([("club", name)])))).font(theme::bold(14.0)).color(theme::TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if controls::button(ui, &t.text("lineup-rival-back", None), controls::Kind::Secondary, true).clicked() {
                    back = true;
                }
            });
        });
        ui.add(egui::Label::new(egui::RichText::new(t.text("lineup-rival-text", None)).font(theme::regular(12.0)).color(theme::MUTED)).wrap());
        ui.add_space(8.0);
        // the club's tactics are [formation, style, marking, wings]
        let mut tactic: Vec<i32> = match plan {
            Some(p) => vec![0, p.rival_tactic[0], p.rival_tactic[1], p.rival_tactic[2]],
            None => world.club(club).tactics.clone(),
        };
        ui.add_enabled_ui(false, |ui| {
            ui.horizontal_top(|ui| {
                let width = ((ui.available_width() - 4.0 * 8.0) / 4.0).clamp(100.0, 180.0);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    menu::field_label(ui, &t.text("lineup-rival-formation", None));
                    let formation = FORMATION_KEYS.get(rival.selected_formation).copied().unwrap_or(FORMATION_KEYS[0]);
                    egui::ComboBox::from_id_salt("lineup-rival-formation").width(width - 8.0).selected_text(t.text(formation, None)).show_ui(ui, |_| {});
                });
                ui.add_space(8.0);
                widgets::tactics_combos(ui, t, "lineup-rival-tactics", &mut tactic);
            });
        });
    });
    back
}
