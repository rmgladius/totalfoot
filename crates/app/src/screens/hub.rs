//! Not in the original: the sidebar's Técnicos, História and Opções open one window each, their
//! screens as tabs (the original opens a menu there, each entry its own window). Each tab is the
//! same screen as its window (`page`), without its own title; Opções keeps its two actions,
//! saving and going back to the start screen, at the window's foot.

use brasfoot_i18n::Translator;
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{champions, club_ranking, codes, coaches, controls, head_to_head, history, leaders, menu, modkit, preferences, team_of_round, trophies, widgets};
use crate::{glyphs, motion, theme};

/// The window's size; on a smaller screen it shrinks.
const SIZE: egui::Vec2 = egui::vec2(1080.0, 700.0);

/// Which menu the window stands for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Hub {
    Coaches,
    History,
    Options,
}

/// What Opções asks of the career screen.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Save,
    CloseCareer,
    /// An update is installed: the game restarts, saved first.
    Restart,
}

/// A tab: one of the menu's screens.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    CoachRanking,
    CoachChanges,
    CoachTrophies,
    Champions,
    ClubRanking,
    NationalRanking,
    Scorers,
    Assists,
    Trophies,
    TeamOfRound,
    TeamOfYear,
    Transfers,
    HeadToHead,
    Preferences,
    PatchNotes,
    Codes,
    Updates,
}

/// The tab shown and each screen's own state, made when its tab first opens.
pub struct HubState {
    pub hub: Hub,
    pub page: Page,
    coaches: Option<coaches::CoachesState>,
    champions: Option<champions::ChampionsState>,
    club_ranking: Option<club_ranking::ClubRankingState>,
    national_ranking: Option<club_ranking::ClubRankingState>,
    scorers: Option<leaders::LeadersState>,
    assists: Option<leaders::LeadersState>,
    team_of_round: Option<team_of_round::TeamOfRoundState>,
    team_of_year: Option<team_of_round::TeamOfRoundState>,
    head_to_head: Option<head_to_head::HeadToHeadState>,
    codes: codes::CodesState,
}

impl HubState {
    /// The window on its first tab: the coaches' ranking, the champions or the preferences.
    pub fn new(hub: Hub) -> Self {
        HubState {
            hub,
            page: match hub {
                Hub::Coaches => Page::CoachRanking,
                Hub::History => Page::Champions,
                Hub::Options => Page::Preferences,
            },
            coaches: None,
            champions: None,
            club_ranking: None,
            national_ranking: None,
            scorers: None,
            assists: None,
            team_of_round: None,
            team_of_year: None,
            head_to_head: None,
            codes: Default::default(),
        }
    }
}

/// The menu's screens, in its order: those that need a club or a coach only with one. The
/// history menu's Bola de Ouro is left out: it is the sidebar's Prêmios.
fn pages(s: &CareerScreen, hub: Hub) -> Vec<Page> {
    let world = &s.career.world;
    match hub {
        Hub::Coaches => {
            let mut list = vec![Page::CoachRanking, Page::CoachChanges];
            if world.club(s.club).coach.is_some() {
                list.push(Page::CoachTrophies);
            }
            list
        }
        Hub::History => {
            let mut list = vec![Page::Champions, Page::ClubRanking];
            if world.game.plays_all_national_teams {
                list.push(Page::NationalRanking);
            }
            list.extend([Page::Scorers, Page::Assists]);
            if s.career.human_club().is_some() {
                list.push(Page::Trophies);
            }
            list.extend([Page::TeamOfRound, Page::TeamOfYear, Page::Transfers, Page::HeadToHead]);
            list
        }
        Hub::Options => {
            let mut list = vec![Page::Preferences, Page::PatchNotes];
            // the codes only with a club or a national team
            if s.career.human_club().is_some() || s.career.human_national_team().is_some() {
                list.push(Page::Codes);
            }
            if cfg!(not(target_arch = "wasm32")) {
                list.push(Page::Updates);
            }
            list
        }
    }
}

fn tab_key(page: Page) -> &'static str {
    match page {
        Page::CoachRanking => "hub-tab-coach-ranking",
        Page::CoachChanges => "hub-tab-coach-changes",
        Page::CoachTrophies => "hub-tab-coach-trophies",
        Page::Champions => "hub-tab-champions",
        Page::ClubRanking => "hub-tab-club-ranking",
        Page::NationalRanking => "hub-tab-national-ranking",
        Page::Scorers => "hub-tab-scorers",
        Page::Assists => "hub-tab-assists",
        Page::Trophies => "hub-tab-trophies",
        Page::TeamOfRound => "hub-tab-team-of-round",
        Page::TeamOfYear => "hub-tab-team-of-year",
        Page::Transfers => "hub-tab-transfers",
        Page::HeadToHead => "hub-tab-head-to-head",
        Page::Preferences => "options-preferences",
        Page::PatchNotes => "preferences-tab-notes",
        Page::Codes => "options-codes",
        Page::Updates => "hub-tab-updates",
    }
}

pub fn window(s: &mut CareerScreen, state: &mut HubState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) -> Option<Action> {
    let mut action = None;
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let list = pages(s, state.hub);
    if !list.contains(&state.page) {
        state.page = list[0];
    }
    let (id, title, icon) = match state.hub {
        Hub::Coaches => ("hub-coaches", "toolbar-coaches", glyphs::COACHES),
        Hub::History => ("hub-history", "toolbar-history", glyphs::HISTORY),
        Hub::Options => ("hub-options", "toolbar-options", glyphs::OPTIONS),
    };
    motion::dialog(ctx, id, open, SIZE, frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(icon), &t.text(title, None)) {
            *open = false;
        }
        let names: Vec<String> = list.iter().map(|&p| t.text(tab_key(p), None)).collect();
        let active = list.iter().position(|&p| p == state.page).unwrap_or(0);
        if let Some(i) = controls::tabs(ui, &names, active) {
            state.page = list[i];
        }
        ui.add_space(12.0);
        if state.hub != Hub::Options {
            page(s, state, ui, t, files);
            return;
        }
        // Opções: the page over its two actions
        let area = modkit::rest(ui, 44.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
        if page(s, state, &mut child, t, files) {
            action = Some(Action::Restart);
        }
        ui.add_space(10.0);
        menu::bar(ui, 34.0, |ui| {
            if controls::button(ui, &t.text("options-close-career", None), controls::Kind::Secondary, true).clicked() {
                action = Some(Action::CloseCareer);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let saving = s.career.saving();
                if controls::button(ui, &t.text("options-save", None), controls::Kind::Primary, !saving).clicked() && !saving {
                    action = Some(Action::Save);
                }
            });
        });
    });
    action
}

/// The tab's screen in the rest of the window. True when the updates' tab asks to restart.
fn page(s: &mut CareerScreen, state: &mut HubState, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> bool {
    let club = s.club;
    match state.page {
        Page::CoachRanking => coaches::page(s, &mut state.coaches, ui, t, files, None),
        Page::CoachChanges => coaches::changes_page(s, ui, t, files, None),
        Page::CoachTrophies => {
            if let Some(coach) = s.career.world.club(club).coach {
                trophies::coach_page(s, ui, t, files, coach, None);
            }
        }
        Page::Champions => {
            let st = state.champions.get_or_insert_with(|| champions::ChampionsState::new(&s.career.world));
            champions::page(s, st, ui, t, files, None);
        }
        Page::ClubRanking => {
            let st = state.club_ranking.get_or_insert_with(Default::default);
            club_ranking::page(s, st, ui, t, files, None);
        }
        Page::NationalRanking => {
            let st = state.national_ranking.get_or_insert_with(|| club_ranking::ClubRankingState { national: true, ..Default::default() });
            club_ranking::page(s, st, ui, t, files, None);
        }
        Page::Scorers => {
            let st = state.scorers.get_or_insert_with(|| leaders::LeadersState::new(&s.career.world, leaders::Board::Scorers, club));
            leaders::page(s, st, ui, t, files, None);
        }
        Page::Assists => {
            let st = state.assists.get_or_insert_with(|| leaders::LeadersState::new(&s.career.world, leaders::Board::Assists, club));
            leaders::page(s, st, ui, t, files, None);
        }
        Page::Trophies => {
            if let Some(mine) = s.career.human_club() {
                trophies::page(s, ui, t, files, mine, None);
            }
        }
        Page::TeamOfRound | Page::TeamOfYear => {
            let year = state.page == Page::TeamOfYear;
            let slot = if year { &mut state.team_of_year } else { &mut state.team_of_round };
            let st = slot.get_or_insert_with(|| team_of_round::TeamOfRoundState::new(&s.career.world, club, year));
            centered(ui, 600.0, |ui| team_of_round::page(s, st, ui, t, files, None));
        }
        Page::Transfers => history::page(s, ui, t, files, None),
        Page::HeadToHead => {
            let st = state.head_to_head.get_or_insert_with(|| s.head_to_head_state());
            centered(ui, 820.0, |ui| head_to_head::page(s, st, ui, t, files, None));
        }
        Page::Preferences => preferences::options_page(s, ui, t, files),
        Page::PatchNotes => preferences::patch_notes(ui, t),
        // in the block of the window, as the version notes and the preferences
        Page::Codes => modkit::boxed(ui, None, true, |ui| codes::page(s, &mut state.codes, ui, t, files, None)),
        Page::Updates => {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let mut restart = false;
                modkit::boxed(ui, None, true, |ui| restart = crate::screens::updates::page(ui, t, None));
                return restart;
            }
        }
    }
    false
}

/// A screen made for a narrower window, in the middle of this one.
fn centered(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let room = ui.available_rect_before_wrap();
    let width = width.min(room.width());
    let rect = egui::Rect::from_min_size(egui::pos2(room.center().x - width / 2.0, room.top()), egui::vec2(width, room.height()));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::top_down(egui::Align::Min)));
    add(&mut child);
    ui.allocate_rect(room, egui::Sense::hover());
}
