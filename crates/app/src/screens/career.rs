//! A career on screen: the main toolbar (`a.eg` as rearranged by `bfmod.BarraPrincipal`) over
//! the main screen, and the game's dialogs as windows above it.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{ClubId, CompetitionId, PlayerId};
use brasfoot_systems::config::Switch;
use eframe::egui;

use crate::Navigation;
use crate::career::{Career, CareerError};
use crate::game_files::GameFiles;
use crate::screens::{
    assets, awards, calendar, champions, codes, friendlies, national_call, national_confirm, national_cover, national_offer, renew_all, season_summary, finances, club_history, club_ranking, coaches, contract, head_to_head, history, home, leaders, lineup, loans, management, market, messages, newspaper, offer, player, player_actions, preferences, proposals, retire, round, satellites, search, simulate, squad_offer, stadium, standings, team_of_round, teams, training, trophies, widgets, youth,
};
use crate::{format, glyphs, motion, theme, view};

pub struct CareerScreen {
    pub career: Career,
    /// The club on the main screen: the player's, or one picked in `Times`.
    pub club: ClubId,
    pub selected_player: Option<PlayerId>,
    /// The squad table's sort (`eg.zj`'s sorter): the column's key and whether descending.
    pub squad_sort: Option<(&'static str, bool)>,
    pub open_player: Option<PlayerId>,
    pub tables_open: bool,
    pub calendar_open: bool,
    pub teams_open: bool,
    pub lineup_open: bool,
    pub lineup_state: Option<lineup::LineupState>,
    pub round_open: bool,
    pub round_state: Option<round::RoundState>,
    pub contract_open: bool,
    pub contract_state: Option<contract::ContractState>,
    pub offer_open: bool,
    pub offer_state: Option<offer::OfferState>,
    pub youth_open: bool,
    pub youth_state: Option<youth::YouthState>,
    pub history_open: bool,
    /// `a.hC(ah, 0)`'s list: one club's transfers, or every club's (`None`, "Todos os times").
    pub history_club: Option<ClubId>,
    /// The club `a.hC` was opened from (the combo's second entry), when opened from `Times`.
    pub history_from: Option<ClubId>,
    pub search_open: bool,
    pub preferences_open: bool,
    /// Not in the original: the window "Códigos".
    pub codes: Option<codes::CodesState>,
    pub training_open: bool,
    pub newspaper_open: bool,
    pub newspaper_state: Option<newspaper::NewspaperState>,
    pub assets: Option<assets::AssetsState>,
    pub stadium: Option<stadium::StadiumState>,
    pub satellites: Option<satellites::SatellitesState>,
    pub management: Option<management::ManagementState>,
    pub finances: Option<finances::FinancesState>,
    pub market: Option<market::MarketState>,
    pub messages_open: bool,
    pub leaders: Option<leaders::LeadersState>,
    pub champions: Option<champions::ChampionsState>,
    pub club_ranking: Option<club_ranking::ClubRankingState>,
    pub head_to_head: Option<head_to_head::HeadToHeadState>,
    pub team_of_round: Option<team_of_round::TeamOfRoundState>,
    pub retire: Option<retire::RetireState>,
    pub club_history: Option<ClubId>,
    pub loans: Option<ClubId>,
    /// Not in the original: every contract of the squad renewed at once.
    pub renew_all: Option<renew_all::RenewAllState>,
    /// Not in the original: the call-up of the national team the human coaches.
    pub national_call: Option<national_call::NationalCallState>,
    /// Not in the original: the answer about a cover of the national team, when keeping him.
    pub national_cover: national_cover::NationalCoverState,
    /// Not in the original: the coach chose to change his national team's squad before
    /// confirming it for the tournament it plays today; the match waits.
    pub national_confirm_later: bool,
    pub sell: Option<player_actions::SellState>,
    pub numbers: Option<player_actions::NumberState>,
    pub messages_state: messages::MessagesState,
    pub coaches_open: bool,
    pub coach_changes_open: bool,
    pub add_coach_open: bool,
    pub add_coach_state: coaches::AddRemoveCoachState,
    pub coaches_state: Option<coaches::CoachesState>,
    pub search_state: Option<search::SearchState>,
    pub trophies_open: bool,
    pub trophies_club: Option<ClubId>,
    pub coach_trophies: Option<brasfoot_model::ids::CoachId>,
    pub viewed_club: Option<ClubId>,
    pub teams_selected_player: Option<PlayerId>,
    pub teams_player_tab: usize,
    pub teams_search: String,
    pub standings_competition: Option<CompetitionId>,
    pub standings_stage: usize,
    pub standings_rounds: bool,
    pub status: Option<(String, egui::Color32)>,
    /// Not in the original: the status text that sends the human to his other team's menu,
    /// gone when he opens it.
    team_warning: Option<String>,
    /// The note of the "Salvar" entry while the save is written and a moment after.
    pub save_toast: Option<super::save_toast::SaveToast>,
    /// The window "Atualizações e versões".
    #[cfg(not(target_arch = "wasm32"))]
    pub updates_open: bool,
    pub awards: Option<awards::AwardsState>,
    /// The season's summary at its end (not in the game).
    pub summary: Option<season_summary::SummaryState>,
    /// `a.h`, "Jogos Amistosos" (F9).
    pub friendly: Option<friendlies::FriendlyState>,
    /// The pre-season window while `mods.pre_season` asks for it.
    pre_season: Option<friendlies::PreSeasonState>,
    /// Whether the season was over at the last frame: the awards open when it ends.
    season_over_seen: bool,
    /// The season and day the mod's tick last ran for.
    ticked_at: Option<(i32, i32)>,
    tick_warned: bool,
    /// The day `eg.qr()` last ran (season, day).
    contracts_checked_at: Option<(i32, i32)>,
    /// "Próximo jogo": the days pass one per frame until the player's next match, a season's
    /// end or a window that asks for the player.
    fast_forward: bool,
    /// "Simular até": the day of the season the days pass up to, the player's matches on the
    /// way played without the screens.
    pub simulate_to: Option<usize>,
    pub simulate_open: bool,
    simulate_state: simulate::SimulateState,
}

/// The width of the bar of screens on the left.
const SIDEBAR: f32 = 188.0;

impl CareerScreen {
    pub fn new(career: Career) -> Self {
        let club = career
            .human_club()
            .or_else(|| {
                let league = view::competitions(&career.world).into_iter().next()?;
                let stage = career.world.competition(league).league?;
                career.world.stage(stage).clubs.first().copied()
            })
            .unwrap_or(ClubId(0));
        CareerScreen {
            club,
            selected_player: None,
            squad_sort: None,
            open_player: None,
            tables_open: false,
            calendar_open: false,
            teams_open: false,
            lineup_open: false,
            lineup_state: None,
            round_open: false,
            round_state: None,
            contract_open: false,
            contract_state: None,
            offer_open: false,
            offer_state: None,
            youth_open: false,
            youth_state: None,
            history_open: false,
            history_club: None,
            history_from: None,
            search_open: false,
            preferences_open: false,
            codes: None,
            training_open: false,
            newspaper_open: false,
            newspaper_state: None,
            assets: None,
            stadium: None,
            satellites: None,
            management: None,
            finances: None,
            market: None,
            messages_open: false,
            leaders: None,
            champions: None,
            club_ranking: None,
            head_to_head: None,
            team_of_round: None,
            retire: None,
            club_history: None,
            loans: None,
            renew_all: None,
            national_call: None,
            national_cover: Default::default(),
            national_confirm_later: false,
            sell: None,
            numbers: None,
            messages_state: Default::default(),
            coaches_open: false,
            coach_changes_open: false,
            add_coach_open: false,
            add_coach_state: Default::default(),
            coaches_state: None,
            search_state: None,
            trophies_open: false,
            trophies_club: None,
            coach_trophies: None,
            viewed_club: None,
            teams_selected_player: None,
            teams_player_tab: 0,
            teams_search: String::new(),
            standings_competition: None,
            standings_stage: 0,
            standings_rounds: false,
            status: None,
            team_warning: None,
            save_toast: None,
            #[cfg(not(target_arch = "wasm32"))]
            updates_open: false,
            awards: None,
            summary: None,
            friendly: None,
            pre_season: None,
            season_over_seen: career.world.game.season_over,
            ticked_at: None,
            tick_warned: false,
            contracts_checked_at: None,
            fast_forward: false,
            simulate_to: None,
            simulate_open: false,
            simulate_state: Default::default(),
            career,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> Navigation {
        let mut navigation = Navigation::Stay;
        self.open_awards_at_season_end(t);
        // f.ap(): the autosave when the days stop for the player's match
        if self.career.autosave_due() {
            self.save_toast = Some(super::save_toast::SaveToast::started(ui.ctx(), self.career.save_in_background()));
        }
        self.mod_tick();
        self.contract_checks();
        self.fast_forward_step(&ui.ctx().clone(), t);
        self.simulate_step(&ui.ctx().clone(), t);
        // Not in the original: the screens on a bar down the left side, grouped, instead of the
        // row of icons along the top; the main screen takes the rest of the window
        egui::Panel::left("sidebar").resizable(false).exact_size(SIDEBAR).show_separator_line(false).frame(egui::Frame::new().fill(theme::HEADER)).show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().line_segment([rect.right_top(), rect.right_bottom()], egui::Stroke::new(1.0, theme::BORDER));
            navigation = self.sidebar(ui, t, files);
        });
        if let Some(outcome) = self.career.finished_save() {
            match &mut self.save_toast {
                Some(toast) => toast.finished(ui.ctx(), outcome),
                // a save nobody watched that failed still says so
                None if outcome.is_err() => self.save_toast = Some(super::save_toast::SaveToast::started(ui.ctx(), outcome)),
                None => {}
            }
        }
        if let Some(toast) = &self.save_toast
            && !super::save_toast::show(toast, ui.ctx(), t)
        {
            self.save_toast = None;
        }
        if let Some((text, color)) = self.status.clone() {
            egui::Panel::bottom("status").frame(egui::Frame::new().fill(theme::HEADER).inner_margin(6)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.colored_label(color, text);
                    if widgets::close_button(ui) {
                        self.status = None;
                    }
                });
            });
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BACKGROUND).inner_margin(12)).show(ui, |ui| {
            home::show(self, ui, t, files);
        });
        newspaper::drain_news(self, t);
        let ctx = ui.ctx().clone();
        // the restart of an update: the career is saved first
        #[cfg(not(target_arch = "wasm32"))]
        if super::updates::window(&ctx, t, &mut self.updates_open) {
            match self.career.save(None) {
                Ok(()) => crate::updater::restart(&ctx),
                Err(e) => self.save_toast = Some(super::save_toast::SaveToast::started(&ctx, Err(e))),
            }
        }
        // the dialogs are drawn while they fade out too
        let mut open = self.tables_open;
        standings::window(self, &ctx, t, files, &mut open);
        self.tables_open = open;
        let mut open = self.calendar_open;
        calendar::window(self, &ctx, t, files, &mut open);
        self.calendar_open = open;
        let mut open = self.teams_open;
        teams::window(self, &ctx, t, files, &mut open);
        self.teams_open = open;
        let mut open = self.lineup_open;
        if open {
            let mut state = self.lineup_state.take();
            lineup::window(self, &mut state, &ctx, t, files, &mut open);
            self.lineup_state = if open { state } else { None };
            self.lineup_open = open;
        }
        let mut open = self.simulate_open;
        if open {
            let mut state = std::mem::take(&mut self.simulate_state);
            simulate::window(self, &mut state, &ctx, t, files, &mut open);
            self.simulate_state = state;
            self.simulate_open = open;
        }
        let mut open = self.round_open;
        if open {
            let mut state = self.round_state.take();
            round::window(self, &mut state, &ctx, t, files, &mut open);
            self.round_state = state;
            self.round_open = open;
        }
        let mut open = self.contract_open;
        if open {
            let mut state = self.contract_state.take();
            contract::window(self, &mut state, &ctx, t, files, &mut open);
            self.contract_state = state;
            self.contract_open = open;
        }
        squad_offer::window(self, &ctx, t, files);
        let mut open = self.youth_open;
        if open {
            let mut state = self.youth_state.take();
            youth::window(self, &mut state, &ctx, t, files, &mut open);
            self.youth_state = state;
            self.youth_open = open;
        }
        let mut open = self.history_open;
        if open {
            history::window(self, &ctx, t, files, &mut open);
            self.history_open = open;
        }
        let mut open = self.search_open;
        if open {
            let mut state = self.search_state.take();
            search::window(self, &mut state, &ctx, t, files, &mut open);
            self.search_state = state;
            self.search_open = open;
        }
        let mut open = self.offer_open;
        if open {
            let mut state = self.offer_state.take();
            offer::window(self, &mut state, &ctx, t, files, &mut open);
            self.offer_state = state;
            self.offer_open = open;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::F3)) && !self.round_open {
            self.preferences_open = true;
        }
        if let Some(club) = self.club_history {
            let mut open = true;
            club_history::window(self, club, &ctx, t, files, &mut open);
            if !open {
                self.club_history = None;
            }
        }
        if let Some(club) = self.loans {
            let mut open = true;
            loans::window(self, club, &ctx, t, files, &mut open);
            if !open {
                self.loans = None;
            }
        }
        // not in the original: the national teams' offer the day kept
        if self.career.world.mods.national_offer.is_some() {
            national_offer::window(self, &ctx, t, files);
        }
        // not in the original: the squad of the national team for the tournament it starts today
        if !self.national_confirm_later && !self.other_window_open() && self.career.national_confirmation().is_some() {
            national_confirm::window(self, &ctx, t, files);
        }
        // not in the original: a national team the coach no longer has (sacked) gives way to
        // his club
        if brasfoot_engine::clubs::is_national_team(&self.career.world, self.club)
            && self.career.human_national_team().map(|(_, team)| team) != Some(self.club)
            && let Some(mine) = self.career.human_club()
        {
            self.club = mine;
            self.selected_player = None;
        }
        // not in the original: an injured player of the human's national team is back
        if self.career.national_cover_back().is_some() {
            let mut state = std::mem::take(&mut self.national_cover);
            national_cover::window(self, &mut state, &ctx, t, files);
            self.national_cover = state;
        }
        if let Some(mut state) = self.renew_all.take() {
            let mut open = true;
            renew_all::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.renew_all = Some(state);
            }
        }
        if let Some(mut state) = self.national_call.take() {
            let mut open = true;
            national_call::window(self, &mut state, &ctx, t, files, &mut open);
            if open && self.career.human_national_team().is_some_and(|(_, team)| team == state.team) {
                self.national_call = Some(state);
            }
        }
        if let Some(mut state) = self.retire.take() {
            let mut open = true;
            retire::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.retire = Some(state);
            }
        }
        if let Some(mut state) = self.sell.take() {
            let mut open = true;
            player_actions::sell_window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.sell = Some(state);
            }
        }
        if let Some(mut state) = self.numbers.take() {
            let mut open = true;
            player_actions::number_window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.numbers = Some(state);
            }
        }
        if let Some(mut state) = self.team_of_round.take() {
            let mut open = true;
            team_of_round::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.team_of_round = Some(state);
            }
        }
        if let Some(mut state) = self.head_to_head.take() {
            let mut open = true;
            head_to_head::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.head_to_head = Some(state);
            }
        }
        if let Some(mut state) = self.club_ranking.take() {
            let mut open = true;
            club_ranking::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.club_ranking = Some(state);
            }
        }
        if let Some(mut state) = self.champions.take() {
            let mut open = true;
            champions::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.champions = Some(state);
            }
        }
        if let Some(mut state) = self.leaders.take() {
            let mut open = true;
            leaders::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.leaders = Some(state);
            }
        }
        let mut open = self.messages_open;
        if open {
            let mut state = std::mem::take(&mut self.messages_state);
            messages::window(self, &mut state, &ctx, t, files, &mut open);
            self.messages_state = state;
            self.messages_open = open;
        }
        let mut open = self.training_open;
        if open && let Some(club) = self.career.human_club() {
            training::window(self, club, &ctx, t, files, &mut open);
            self.training_open = open;
        }
        if let Some(club) = self.career.human_club() {
            if let Some(mut state) = self.assets.take() {
                let mut open = true;
                assets::window(self, &mut state, club, &ctx, t, files, &mut open);
                if state.open_classic {
                    self.stadium = Some(stadium::StadiumState::new(&self.career.world, club));
                } else if state.open_youth {
                    self.youth_state = Some(youth::YouthState::new(club));
                    self.youth_open = true;
                } else if open {
                    self.assets = Some(state);
                }
            }
            if let Some(mut state) = self.stadium.take() {
                let mut open = true;
                stadium::window(self, &mut state, club, &ctx, t, files, &mut open);
                if open {
                    self.stadium = Some(state);
                }
            }
        }
        if let Some(mut state) = self.satellites.take() {
            let mut open = true;
            satellites::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.satellites = Some(state);
            }
        }
        if let Some(mut state) = self.management.take() {
            let mut open = true;
            management::window(self, &mut state, &ctx, t, files, &mut open);
            if state.open_sponsors {
                // CaixaDialog.mostrarPatrocinios
                state.open_sponsors = false;
                self.finances = Some(finances::FinancesState::new(3));
            }
            if open {
                self.management = Some(state);
            }
        }
        if let Some(mut state) = self.finances.take() {
            let mut open = true;
            finances::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.finances = Some(state);
            }
        }
        if let Some(mut state) = self.market.take() {
            let mut open = true;
            market::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.market = Some(state);
            }
        }
        proposals::master_window(self, &ctx, t, files);
        proposals::investor_window(self, &ctx, t, files);
        let mut open = self.newspaper_open;
        if open {
            let mut state = self.newspaper_state.take().unwrap_or_default();
            newspaper::window(self, &mut state, &ctx, t, files, &mut open);
            self.newspaper_state = Some(state);
            self.newspaper_open = open;
        }
        let mut open = self.preferences_open;
        if open {
            preferences::window(self, &ctx, t, files, &mut open);
            self.preferences_open = open;
        }
        if let Some(mut state) = self.codes.take() {
            let mut open = true;
            codes::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.codes = Some(state);
            }
        }
        let mut open = self.coaches_open;
        if open {
            let mut state = self.coaches_state.take();
            coaches::window(self, &mut state, &ctx, t, files, &mut open);
            self.coaches_state = state;
            self.coaches_open = open;
        }
        let mut open = self.coach_changes_open;
        if open {
            coaches::changes_window(self, &ctx, t, files, &mut open);
            self.coach_changes_open = open;
        }
        let mut open = self.add_coach_open;
        if open {
            let mut state = std::mem::take(&mut self.add_coach_state);
            coaches::add_remove_window(self, &mut state, &ctx, t, files, &mut open);
            self.add_coach_state = state;
            self.add_coach_open = open;
        }
        let mut open = self.trophies_open;
        if open {
            let club = self.trophies_club.unwrap_or(self.club);
            trophies::window(self, &ctx, t, files, club, &mut open);
            self.trophies_open = open;
        }
        if let Some(coach) = self.coach_trophies {
            let mut open = true;
            trophies::coach_window(self, &ctx, t, files, coach, &mut open);
            if !open {
                self.coach_trophies = None;
            }
        }
        if let Some(p) = self.open_player {
            let mut open = true;
            player::window(self, &ctx, t, files, p, &mut open);
            if !open {
                self.open_player = None;
            }
        }
        if let Some(mut state) = self.awards.take() {
            let mut open = true;
            awards::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.awards = Some(state);
            }
        } else if let Some(state) = self.summary.take() {
            // the ceremony opens over the summary, which comes back when it closes
            match season_summary::window(self, &state, &ctx, t, files) {
                season_summary::SummaryAction::Stay => self.summary = Some(state),
                season_summary::SummaryAction::Close => {}
                season_summary::SummaryAction::Ceremony => {
                    let season = brasfoot_systems::awards::season::Season::current(&self.career.world);
                    self.awards = Some(awards::AwardsState::new(&self.career.world, season, true, awards::Tab::BallonDor));
                    self.summary = Some(state);
                }
                season_summary::SummaryAction::NewSeason => {
                    self.advance_one_day(t);
                }
            }
        }
        if let Some(mut state) = self.friendly.take() {
            let mut open = true;
            friendlies::window(self, &mut state, &ctx, t, files, &mut open);
            if open {
                self.friendly = Some(state);
            }
        }
        // f.aa(): the pre-season screens before the season's first day
        if self.career.world.mods.pre_season.is_some() {
            let mut state = self.pre_season.take().unwrap_or_else(|| friendlies::PreSeasonState::new(&mut self.career, t));
            if !friendlies::pre_season_window(self, &mut state, &ctx, t, files) {
                self.pre_season = Some(state);
            }
        } else {
            self.pre_season = None;
        }
        // a.eg: F9, "Jogos Amistosos"
        if ctx.input(|i| i.key_pressed(egui::Key::F9)) && !self.round_open {
            self.open_friendlies();
        }
        navigation
    }

    /// The patched season-end screen `a.cR` hands the season to the mod, which shows its awards
    /// (`BolaDeOuro.fimDeTemporada`). Here the season's summary comes first, with the awards'
    /// winners in it and the whole ceremony a click away.
    fn open_awards_at_season_end(&mut self, t: &Translator) {
        let over = self.career.world.game.season_over;
        if over && !self.season_over_seen {
            self.summary = Some(season_summary::SummaryState::new(&self.career.world, t));
        }
        self.season_over_seen = over;
    }

    /// `eg.re()`: "Jogos Amistosos" for the human coach's club, while the season runs.
    pub fn open_friendlies(&mut self) {
        // not in the original: the national team's friendlies from its menu
        let national = self.career.human_national_team().map(|(_, team)| team).filter(|&team| team == self.club);
        let Some(club) = national.or_else(|| self.career.human_club()) else { return };
        if self.career.world.game.season_over || self.career.world.mods.pre_season.is_some() {
            return;
        }
        self.friendly = Some(friendlies::FriendlyState::new(&mut self.career, club));
    }

    /// `components.m` calls `BolaDeOuro.tick` each time the main screen is built: here once per
    /// day shown. At a season's end the game shows its season-end screen instead.
    fn mod_tick(&mut self) {
        let world = &self.career.world;
        let today = (world.season(), world.game.day);
        if world.game.season_over || world.mods.pre_season.is_some() || self.ticked_at == Some(today) {
            return;
        }
        self.ticked_at = Some(today);
        // what is not ported yet is said once, not every day
        if let Err(CareerError::NotPortedYet(what)) = self.career.mod_tick()
            && !self.tick_warned
        {
            self.tick_warned = true;
            eprintln!("mod tick not ported yet: {what}");
        }
    }

    /// `eg.qr()` once per day shown on the human's own club, the warnings also as a toast.
    fn contract_checks(&mut self) {
        let world = &self.career.world;
        let today = (world.season(), world.game.day);
        let Some(club) = self.career.human_club() else { return };
        if self.club != club || self.contracts_checked_at == Some(today) || self.fast_forward {
            return;
        }
        self.contracts_checked_at = Some(today);
        let notes = self.career.contract_checks(club);
        for (players, title, body) in [
            (&notes.ending, "notice-contracts-ending-title", "notice-contracts-ending-body"),
            (&notes.ended, "notice-contracts-ended-title", "notice-contracts-ended-body"),
        ] {
            if players.is_empty() {
                continue;
            }
            let world = &self.career.world;
            let mut names: Vec<String> = players.iter().take(3).map(|&p| world.player(p).name.clone()).collect();
            if players.len() > 3 {
                names.push("…".to_owned());
            }
            let count = players.len().to_string();
            let args = [("count", count), ("names", names.join(", "))];
            crate::notices::push(
                crate::notices::Notice::new(crate::notices::Kind::Warning, crate::notices::Text::key_with(title, &args[..1]))
                    .body(crate::notices::Text::key_with(body, &args))
                    .action(crate::notices::Text::key("notice-contracts-action"), crate::notices::Action::App(crate::notices::Request::OpenMessages))
                    .sticky(),
            );
        }
    }

    /// The toolbar's "Estádio": the mod's window with `PATRIMONIO` on, else the game's.
    pub fn open_stadium(&mut self) {
        let Some(club) = self.career.human_club() else { return };
        if !assets::available(&self.career.world, Some(club)) {
            return;
        }
        if self.career.systems.config.on(Switch::Assets) {
            self.assets = Some(assets::AssetsState::new(self, club));
        } else {
            self.stadium = Some(stadium::StadiumState::new(&self.career.world, club));
        }
    }

    /// `BolaDeOuro.mostrarHistorico`: the awards window from the toolbar, on the winners.
    pub fn open_awards_history(&mut self) {
        let season = self.career.systems.open_awards(&mut self.career.world);
        self.awards = Some(awards::AwardsState::new(&self.career.world, season, false, awards::Tab::Winners));
    }

    /// `eg.rh()`: the head-to-head of the club and its next opponent.
    pub fn open_head_to_head(&mut self) {
        let world = &self.career.world;
        let rival = view::next_match(world, self.club).and_then(|m| {
            let g = world.game_match(m);
            if g.home == Some(self.club) { g.away } else { g.home }
        });
        self.head_to_head = Some(head_to_head::HeadToHeadState::new(self.club, rival));
    }

    /// The toolbar in the mod's order: the club, the football world, the newspaper, the game.
    /// Not in the original: the screens on a bar down the left (`a.eg`'s toolbar, `BarraPrincipal`,
    /// grouped): the club's, the competitions' and the football world's, the date on top.
    fn sidebar(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> Navigation {
        let mut navigation = Navigation::Stay;
        let config = self.career.systems.config.clone();
        let has_club = self.career.human_club().is_some();
        let mine = self.career.human_club();
        let national = self.career.human_national_team().map(|(_, team)| team);
        let _ = files;
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
        ui.add_space(14.0);
        ui.vertical_centered(|ui| {
            let logo = egui::Image::from_bytes("bytes://totalfoot-logo.png", &include_bytes!("../../assets/logo.png")[..]).fit_to_exact_size(egui::vec2(148.0, 37.0));
            ui.add(logo);
            ui.add_space(8.0);
            let today = format::date(t, &self.career.runtime.clock, self.career.world.today_millis());
            ui.label(egui::RichText::new(today).font(theme::bold(13.0)).color(egui::Color32::WHITE));
            #[cfg(not(target_arch = "wasm32"))]
            {
                ui.add_space(6.0);
                if super::updates::toolbar_pill(ui, t) {
                    self.updates_open = true;
                }
            }
        });
        ui.add_space(6.0);
        let not_yet = t.text("toolbar-not-ported", None);
        // the entries share the room left; on a short window they come closer
        let entries = 15 + mine.is_some() as usize + national.is_some() as usize + training::available(&self.career.world, mine) as usize + config.on(Switch::Satellites) as usize;
        let height = ((ui.available_height() - 3.0 * SECTION - 10.0) / entries as f32).clamp(24.0, 32.0);
        ui.data_mut(|d| d.insert_temp(egui::Id::unique(TOOL_WIDTH), height));
        egui::ScrollArea::vertical().id_salt("sidebar-scroll").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
            nav_section(ui, &t.text("nav-section-club", None));
            // not in the original: the main screen of the human's club and, when he coaches one,
            // of his national team; the one on screen is lit
            if let Some(mine) = mine
                && tool_button_lit(ui, t, "toolbar-my-club", glyphs::MY_CLUB, true, "", self.club == mine).clicked()
            {
                self.show_team(mine);
            }
            if let Some(team) = national
                && tool_button_lit(ui, t, "toolbar-national-team", glyphs::NATIONAL_TEAM, true, "", self.club == team).clicked()
            {
                self.show_team(team);
            }
            if tool_button(ui, t, files, "toolbar-agenda", glyphs::CALENDAR, true, "").clicked() {
                self.calendar_open = true;
            }
            // eg: the training button only with individual skills and a club; not in the original,
            // with the classic strength too, for the training load
            if training::available(&self.career.world, self.career.human_club()) && tool_button(ui, t, files, "toolbar-training", glyphs::TRAINING, true, "").clicked() {
                self.training_open = true;
            }
            let youth = if config.on(Switch::Youth) { "toolbar-academy" } else { "toolbar-youth" };
            if tool_button(ui, t, files, youth, glyphs::YOUTH, true, "").clicked() {
                self.youth_state = Some(youth::YouthState::new(self.club));
                self.youth_open = true;
            }
            // eg.ra(), or PatrimonioDialog.mostrar with PATRIMONIO on; only with a stadium
            let stadium_club = self.career.human_club().filter(|_| assets::available(&self.career.world, self.career.human_club()));
            if tool_button(ui, t, files, "toolbar-stadium", glyphs::STADIUM, stadium_club.is_some(), &not_yet).clicked() {
                self.open_stadium();
            }
            if config.on(Switch::Satellites) && tool_button(ui, t, files, "toolbar-satellites", glyphs::SATELLITES, true, "").clicked() {
                self.satellites = Some(satellites::SatellitesState::new(self));
            }
            if tool_button(ui, t, files, "toolbar-management", glyphs::MANAGEMENT, true, "").clicked() {
                self.management = Some(management::ManagementState::new());
            }
            if has_club && tool_button(ui, t, files, "toolbar-finances", glyphs::FINANCES, true, "").clicked() {
                self.finances = Some(finances::FinancesState::new(0));
            }
            nav_section(ui, &t.text("nav-section-competitions", None));
            if tool_button(ui, t, files, "toolbar-tables", glyphs::TABLES, true, "").clicked() {
                self.standings_competition = view::next_match(&self.career.world, self.club)
                    .and_then(|m| self.career.world.game_match(m).competition)
                    .or_else(|| view::league_place(&self.career.world, self.club).map(|(c, _)| c));
                self.standings_stage = self
                    .standings_competition
                    .map(|c| standings::default_stage_index(&self.career.world, c))
                    .unwrap_or(0);
                self.tables_open = true;
            }
            // Prêmios is the mod's awards and Hall of Fame (BolaDeOuro.mostrarHistorico), not the
            // club's trophies, which open from the main screen
            if tool_button(ui, t, files, "toolbar-awards", glyphs::AWARDS, true, "").clicked() {
                self.open_awards_history();
            }
            // eg.HA: the history menu, a separator between every entry
            let history_button = tool_button(ui, t, files, "toolbar-history", glyphs::HISTORY, true, "");
            egui::Popup::menu(&history_button).align(egui::RectAlign::RIGHT_START).show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let world = &self.career.world;
                let mut entries: Vec<(&str, Option<HistoryEntry>)> = vec![
                    ("history-menu-champions", Some(HistoryEntry::Champions)),
                    ("history-menu-club-ranking", Some(HistoryEntry::ClubRanking)),
                ];
                if world.game.plays_all_national_teams {
                    entries.push(("history-menu-national-ranking", Some(HistoryEntry::NationalRanking)));
                }
                entries.push(("history-menu-top-scorers", Some(HistoryEntry::Scorers)));
                entries.push(("history-menu-assists", Some(HistoryEntry::Assists)));
                if has_club {
                    entries.push(("history-menu-trophies", Some(HistoryEntry::Trophies)));
                }
                entries.push(("history-menu-team-of-round", Some(HistoryEntry::TeamOfRound)));
                entries.push(("history-menu-team-of-year", Some(HistoryEntry::TeamOfYear)));
                entries.push(("history-menu-golden-ball", Some(HistoryEntry::GoldenBall)));
                entries.push(("history-menu-transfers", Some(HistoryEntry::Transfers)));
                entries.push(("history-menu-head-to-head", Some(HistoryEntry::HeadToHead)));
                for (i, (key, entry)) in entries.into_iter().enumerate() {
                    if i > 0 {
                        widgets::menu_separator(ui);
                    }
                    if widgets::menu_entry(ui, &t.text(key, None), entry.is_some(), &not_yet) {
                        match entry {
                            Some(HistoryEntry::Trophies) => {
                                self.trophies_club = self.career.human_club();
                                self.trophies_open = true;
                            }
                            Some(HistoryEntry::Transfers) => {
                                self.history_club = None;
                                self.history_from = None;
                                self.history_open = true;
                            }
                            Some(HistoryEntry::HeadToHead) => self.open_head_to_head(),
                            Some(HistoryEntry::TeamOfRound) => self.team_of_round = Some(team_of_round::TeamOfRoundState::new(&self.career.world, self.club, false)),
                            Some(HistoryEntry::TeamOfYear) => self.team_of_round = Some(team_of_round::TeamOfRoundState::new(&self.career.world, self.club, true)),
                            Some(HistoryEntry::ClubRanking) => self.club_ranking = Some(Default::default()),
                            Some(HistoryEntry::NationalRanking) => self.club_ranking = Some(club_ranking::ClubRankingState { national: true, ..Default::default() }),
                            Some(HistoryEntry::Champions) => self.champions = Some(champions::ChampionsState::new(&self.career.world)),
                            Some(HistoryEntry::GoldenBall) => self.open_awards_history(),
                            Some(HistoryEntry::Scorers) => self.leaders = Some(leaders::LeadersState::new(&self.career.world, leaders::Board::Scorers, self.club)),
                            Some(HistoryEntry::Assists) => self.leaders = Some(leaders::LeadersState::new(&self.career.world, leaders::Board::Assists, self.club)),
                            None => {}
                        }
                        ui.close();
                    }
                }
            });
            nav_section(ui, &t.text("nav-section-world", None));
            if tool_button(ui, t, files, "toolbar-teams", glyphs::TEAMS, true, "").clicked() {
                self.teams_open = true;
            }
            if tool_button(ui, t, files, "toolbar-search", glyphs::SEARCH, true, "").clicked() {
                self.search_open = true;
            }
            // eg.Hz: the coaches' menu
            let coaches_button = tool_button(ui, t, files, "toolbar-coaches", glyphs::COACHES, true, "");
            egui::Popup::menu(&coaches_button).align(egui::RectAlign::RIGHT_START).show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if widgets::menu_entry(ui, &t.text("coaches-menu-ranking", None), true, "") {
                    self.coaches_state = None;
                    self.coaches_open = true;
                    ui.close();
                }
                // not in the original: no "Adicionar/remover técnico"; a second human coach is
                // not handled by the rest of the game (one human club)
                widgets::menu_separator(ui);
                if widgets::menu_entry(ui, &t.text("coaches-menu-latest-changes", None), true, "") {
                    self.coach_changes_open = true;
                    ui.close();
                }
                widgets::menu_separator(ui);
                // eg.rx(): the trophies of the club's coach
                let coach = self.career.world.club(self.club).coach;
                if widgets::menu_entry(ui, &t.text("coaches-menu-trophies", None), coach.is_some(), &not_yet) {
                    self.coach_trophies = coach;
                    ui.close();
                }
            });
            if tool_button(ui, t, files, "toolbar-market", glyphs::MARKET, true, "").clicked() {
                self.market = Some(market::MarketState::new(0));
            }
            if tool_button(ui, t, files, "toolbar-newspaper", glyphs::NEWSPAPER, true, "").clicked() {
                self.newspaper_open = true;
            }
            ui.add_space(6.0);
            let rect = ui.available_rect_before_wrap();
            ui.painter().line_segment([egui::pos2(rect.left() + 14.0, rect.top()), egui::pos2(rect.right() - 14.0, rect.top())], egui::Stroke::new(1.0, theme::BORDER));
            ui.add_space(6.0);
            let options = tool_button(ui, t, files, "toolbar-options", glyphs::OPTIONS, true, "");
            egui::Popup::menu(&options).align(egui::RectAlign::RIGHT_END).show(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                // eg.Hy: Preferências (F3)
                if widgets::menu_entry(ui, &t.text("options-preferences", None), true, "") {
                    self.preferences_open = true;
                    ui.close();
                }
                widgets::menu_separator(ui);
                // Not in the original: the codes window
                if widgets::menu_entry(ui, &t.text("options-codes", None), has_club || national.is_some(), &t.text("codes-no-club", None)) {
                    self.codes = Some(Default::default());
                    ui.close();
                }
                widgets::menu_separator(ui);
                if widgets::menu_entry(ui, &t.text("options-save", None), true, "") {
                    if !self.career.saving() {
                        self.save_toast = Some(super::save_toast::SaveToast::started(ui.ctx(), self.career.save_in_background()));
                    }
                    ui.close();
                }
                #[cfg(not(target_arch = "wasm32"))]
                if widgets::menu_entry(ui, &t.text("options-updates", None), true, "") {
                    self.updates_open = true;
                    ui.close();
                }
                widgets::menu_separator(ui);
                if widgets::menu_entry(ui, &t.text("options-close-career", None), true, "") {
                    navigation = Navigation::CloseCareer;
                }
            });
        });
        navigation
    }



    /// The day's button: `Escalar Time` for the player's club, or a day of the AI's world. With
    /// a club of the player's, "Próximo jogo" passes the days up to his next match and "Simular
    /// até" up to a day he picks (neither in the original).
    /// Not in the original: the day's buttons side by side at the right of `row`, the day's own
    /// last and in the accent.
    pub fn play_button(&mut self, ui: &mut egui::Ui, t: &Translator, _files: &GameFiles, row: egui::Rect) {
        let human = self.career.human_club().is_some();
        let waiting = self.career.human_waiting().is_some();
        let key = if waiting { "home-pick-team" } else { "toolbar-advance" };
        let enabled = self.career.can_advance() || human;
        let running = self.fast_forward || self.simulate_to.is_some();
        let season_on = human && !self.career.world.game.season_over;
        let skip = season_on && !waiting;
        let width_of = |ui: &egui::Ui, text: &str| (ui.painter().layout_no_wrap(text.to_owned(), theme::bold(13.0), theme::TEXT).size().x + 58.0).max(128.0);
        let mut right = row.right();
        let mut place = |w: f32| {
            let r = egui::Rect::from_min_max(egui::pos2(right - w, row.top()), egui::pos2(right, row.bottom()));
            right -= w + 8.0;
            r
        };
        let day_rect = place(width_of(ui, &t.text(key, None)).max(150.0));
        let skip_label = if self.fast_forward { "toolbar-fast-forward-stop" } else { "toolbar-fast-forward" };
        let skip_rect = skip.then(|| place(width_of(ui, &t.text(skip_label, None))));
        let simulate_rect = season_on.then(|| place(width_of(ui, &t.text("toolbar-simulate", None))));
        // not in the original: the match waiting is another team's (the club's on the national
        // team's screen, or the other way round): the button stays off and says where to go
        let elsewhere = waiting.then(|| self.career.human_waiting_for(self.club).is_none()).unwrap_or(false);
        let wrong = elsewhere.then(|| self.career.human_waiting().map(|(team, _)| self.other_team_text(t, "play-wrong-team", team, None))).flatten();
        let day = day_button(ui, day_rect, "play-day", &t.text(key, None), glyphs::LINEUP, enabled && !running && wrong.is_none(), true);
        let day = if !enabled {
            day.on_hover_text(t.text("advance-human-not-ported", None))
        } else if let Some(text) = &wrong {
            day.on_hover_text(text)
        } else {
            day
        };
        if let Some(text) = wrong {
            if day.clicked() {
                self.warn_team(text);
            }
        } else if enabled && !running && day.clicked() {
            if waiting && self.career.national_confirmation().is_some() {
                // not in the original: the squad is confirmed before the line-up
                self.national_confirm_later = false;
            } else if waiting {
                self.lineup_state = None;
                self.lineup_open = true;
            } else {
                self.advance_one_day(t);
            }
        }
        if let Some(skip_rect) = skip_rect {
            let label = if self.fast_forward { "toolbar-fast-forward-stop" } else { "toolbar-fast-forward" };
            // not in the original: another of his teams plays first; the days would stop on its
            // match, so the button stays off and says where to go
            let first = (!self.fast_forward).then(|| self.other_team_first()).flatten();
            let wrong = first.map(|(team, day)| {
                let date = format::date(t, &self.career.runtime.clock, self.career.world.game.days[day].date);
                self.other_team_text(t, "play-wrong-team-next", team, Some(date))
            });
            let response = day_button(ui, skip_rect, "play-skip", &t.text(label, None), glyphs::SOCCER_BALL, self.simulate_to.is_none() && wrong.is_none(), false);
            let response = response.on_hover_text(wrong.clone().unwrap_or_else(|| t.text("toolbar-fast-forward-tip", None)));
            if let Some(text) = wrong {
                if response.clicked() {
                    self.warn_team(text);
                }
            } else if response.clicked() && self.simulate_to.is_none() {
                self.fast_forward = !self.fast_forward;
            }
        }
        if let Some(simulate_rect) = simulate_rect {
            let (label, tip) = if self.simulate_to.is_some() {
                (t.text("toolbar-fast-forward-stop", None), simulate::running_tip(self, t))
            } else {
                (t.text("toolbar-simulate", None), t.text("toolbar-simulate-tip", None))
            };
            let response = day_button(ui, simulate_rect, "play-simulate", &label, glyphs::CALENDAR, !self.fast_forward, false).on_hover_text(tip);
            if response.clicked() && !self.fast_forward {
                if self.simulate_to.is_some() {
                    self.simulate_to = None;
                } else {
                    self.simulate_open = true;
                }
            }
        }
    }

    /// Not in the original: "Meu Clube" and "Seleção" show the team; the warning that sent the
    /// human there goes.
    fn show_team(&mut self, team: ClubId) {
        self.club = team;
        self.selected_player = None;
        if self.team_warning.is_some() && self.status.as_ref().map(|(text, _)| text) == self.team_warning.as_ref() {
            self.status = None;
        }
        self.team_warning = None;
    }

    /// Not in the original: the status bar sends the human to his other team's menu.
    pub fn warn_team(&mut self, text: String) {
        self.status = Some((text.clone(), theme::WARN));
        self.team_warning = Some(text);
    }

    /// Not in the original: the warning that a match belongs to another of the human's teams,
    /// naming it and the toolbar menu that shows it.
    pub fn other_team_text(&self, t: &Translator, key: &str, team: ClubId, date: Option<String>) -> String {
        let national = self.career.human_national_team().is_some_and(|(_, n)| n == team);
        let menu = t.text(if national { "toolbar-national-team" } else { "toolbar-my-club" }, None);
        let name = widgets::club_name(t, &self.career.world, team);
        t.text(key, Some(&args([("team", name), ("menu", menu), ("date", date.unwrap_or_default())])))
    }

    /// Not in the original: another of the human's teams whose next match comes before the next
    /// one of the team on screen (or the team on screen has none), with that match's day.
    fn other_team_first(&self) -> Option<(ClubId, usize)> {
        let world = &self.career.world;
        let next_day = |team: ClubId| view::next_match(world, team).and_then(|m| world.game.days.iter().position(|d| d.matches.contains(&m)));
        let here = next_day(self.club);
        self.career
            .human_teams()
            .into_iter()
            .filter(|&team| team != self.club)
            .filter_map(|team| next_day(team).map(|day| (team, day)))
            .filter(|&(_, day)| here.is_none_or(|h| day < h))
            .min_by_key(|&(_, day)| day)
    }

    /// One day of the world; what is not ported yet goes to the status bar. False when the day
    /// did not pass.
    fn advance_one_day(&mut self, t: &Translator) -> bool {
        // the pre-season window starts the season itself
        if self.career.world.mods.pre_season.is_some() {
            return false;
        }
        match self.career.advance() {
            Ok(()) => {
                self.status = None;
                true
            }
            Err(CareerError::NotPortedYet(what)) => {
                self.status = Some((t.text("status-not-ported", Some(&args([("what", what)]))), theme::WARN));
                false
            }
            Err(CareerError::Read(e)) => {
                self.status = Some((e, theme::BAD));
                false
            }
        }
    }

    /// Whether something asks for the player: his match, a season's end, or a window open.
    fn needs_player(&self) -> bool {
        let world = &self.career.world;
        self.career.human_club().is_none() || world.game.season_over || self.career.human_waiting().is_some() || self.window_open()
    }

    /// A window over the main screen, the game's (a proposal, the awards) or one the player
    /// opened: the days wait for it to close.
    fn window_open(&self) -> bool {
        self.other_window_open() || (!self.national_confirm_later && self.career.national_confirmation().is_some())
    }

    /// The windows of [`Self::window_open`] but the national team's confirmation, which waits
    /// for them.
    fn other_window_open(&self) -> bool {
        let world = &self.career.world;
        self.awards.is_some()
            || self.summary.is_some()
            || self.friendly.is_some()
            || world.mods.pre_season.is_some()
            || !self.career.systems.squad_offers.is_empty()
            || !world.mods.master_sponsor.offers.is_empty()
            || world.mods.investor.shown.is_some()
            || self.lineup_open
            || self.round_open
            || self.contract_open
            || self.offer_open
            || self.youth_open
            || self.newspaper_open
            || self.messages_open
            || self.preferences_open
            || self.retire.is_some()
            || self.renew_all.is_some()
            || self.national_call.is_some()
            || world.mods.national_offer.is_some()
            || self.career.national_cover_back().is_some()
            || self.sell.is_some()
            || self.market.is_some()
            || self.finances.is_some()
            || self.management.is_some()
            || self.simulate_open
    }

    /// One day of the fast forward per frame, so that each day's mod tick, news and windows
    /// come as they do with the day button.
    fn fast_forward_step(&mut self, ctx: &egui::Context, t: &Translator) {
        if !self.fast_forward {
            return;
        }
        if self.needs_player() || !self.advance_one_day(t) {
            self.fast_forward = false;
            return;
        }
        ctx.request_repaint();
    }

    /// One day of "Simular até" per frame. The player's match day plays without the screens;
    /// a window waits for him and the days go on when it closes. Stops on the chosen day, at
    /// the season's end, or when something not ported is reached.
    fn simulate_step(&mut self, ctx: &egui::Context, t: &Translator) {
        let Some(target) = self.simulate_to else { return };
        let world = &self.career.world;
        if self.career.human_club().is_none() || world.game.season_over || world.game.day.max(0) as usize >= target {
            self.simulate_to = None;
            return;
        }
        if self.window_open() {
            return;
        }
        // not in the original: the squad of a tournament is confirmed by hand
        if self.career.national_confirmation().is_some() {
            self.national_confirm_later = false;
            return;
        }
        if self.career.human_waiting().is_some() {
            if let Err(e) = self.career.auto_play_human_day() {
                let text = match e {
                    CareerError::NotPortedYet(what) => t.text("status-not-ported", Some(&args([("what", what)]))),
                    CareerError::Read(e) => e,
                };
                self.status = Some((text, theme::WARN));
                self.simulate_to = None;
                return;
            }
        } else if !self.advance_one_day(t) {
            self.simulate_to = None;
            return;
        }
        ctx.request_repaint();
    }
}

/// A 36-pixel button of the day's row: icon and text centered.
/// A button of the day's row: its icon and text centered; `primary`, in the accent. Only its
/// color changes under the mouse.
fn day_button(ui: &mut egui::Ui, rect: egui::Rect, id: &str, text: &str, glyph: &str, enabled: bool, primary: bool) -> egui::Response {
    let response = ui.interact(rect, ui.make_persistent_id(id), egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, text));
    let hover = motion::toward(ui.ctx(), response.id, response.hovered() && enabled, motion::HOVER);
    let pressed = enabled && response.is_pointer_button_down_on();
    let (fill, stroke) = if primary && enabled {
        (if pressed { theme::ACCENT_DOWN } else { motion::mix(theme::ACCENT, theme::ACCENT_HOVER, hover) }, theme::ACCENT)
    } else {
        (if pressed { theme::PANEL_HIGH } else { motion::mix(theme::CARD, theme::CARD_HOVER, hover) }, theme::BORDER)
    };
    ui.painter().rect(rect, 6.0, fill, egui::Stroke::new(1.0, stroke), egui::StrokeKind::Inside);
    if response.hovered() {
        ui.ctx().set_cursor_icon(if enabled { egui::CursorIcon::PointingHand } else { egui::CursorIcon::NotAllowed });
    }
    let color = if !enabled {
        theme::MUTED
    } else if primary {
        egui::Color32::WHITE
    } else {
        theme::TEXT
    };
    let galley = ui.painter().layout_no_wrap(text.to_string(), theme::bold(13.0), color);
    let icon = 18.0;
    let total = icon + 8.0 + galley.size().x;
    let start = rect.center().x - total / 2.0;
    let tint = if !enabled {
        theme::MUTED
    } else if primary {
        egui::Color32::WHITE
    } else {
        theme::ACCENT
    };
    widgets::paint_icon(ui.painter(), egui::Rect::from_center_size(egui::pos2(start + icon / 2.0, rect.center().y), egui::vec2(icon, icon)), glyph, tint);
    ui.painter().galley(egui::pos2(start + icon + 8.0, rect.center().y - galley.size().y / 2.0), galley, color);
    response
}

/// Where the sidebar keeps its entries' height for the frame.
const TOOL_WIDTH: &str = "tool-button-width";
/// The room of a group's title in the sidebar.
const SECTION: f32 = 28.0;

/// A group's title in the sidebar.
fn nav_section(ui: &mut egui::Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), SECTION), egui::Sense::hover());
    ui.painter().text(egui::pos2(rect.left() + 18.0, rect.bottom() - 7.0), egui::Align2::LEFT_BOTTOM, text.to_uppercase(), theme::bold(10.5), theme::MUTED);
}

fn tool_button(ui: &mut egui::Ui, t: &Translator, _files: &GameFiles, key: &str, glyph: &str, enabled: bool, not_ported: &str) -> egui::Response {
    tool_button_lit(ui, t, key, glyph, enabled, not_ported, false)
}

/// An entry of the sidebar: the icon, then its name. `lit`, it shows the screen on view: a soft
/// fill and an accent mark on its left.
fn tool_button_lit(ui: &mut egui::Ui, t: &Translator, key: &str, glyph: &str, enabled: bool, not_ported: &str, lit: bool) -> egui::Response {
    let height = ui.data(|d| d.get_temp::<f32>(egui::Id::unique(TOOL_WIDTH))).unwrap_or(30.0);
    let (outer, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let text = t.text(key, None);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &text));
    let rect = outer.shrink2(egui::vec2(8.0, 1.0));
    let hover = motion::toward(ui.ctx(), response.id, response.hovered() && enabled, motion::HOVER);
    if lit {
        ui.painter().rect_filled(rect, 6.0, theme::SELECTION.gamma_multiply(0.55));
        let mark = egui::Rect::from_min_size(egui::pos2(outer.left(), rect.top() + 5.0), egui::vec2(3.0, rect.height() - 10.0));
        ui.painter().rect_filled(mark, 1.5, theme::ACCENT);
    } else if hover > 0.0 {
        ui.painter().rect_filled(rect, 6.0, theme::PANEL_HIGH.gamma_multiply(hover));
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let tint = if !enabled {
        theme::MUTED.gamma_multiply(0.7)
    } else if lit {
        theme::ACCENT
    } else {
        motion::mix(theme::MUTED, theme::TEXT, hover)
    };
    let icon = egui::Rect::from_center_size(egui::pos2(rect.left() + 18.0, rect.center().y), egui::vec2(18.0, 18.0));
    widgets::paint_icon(ui.painter(), icon, glyph, tint);
    let color = if !enabled {
        theme::MUTED
    } else if lit {
        egui::Color32::WHITE
    } else {
        motion::mix(theme::TEXT, egui::Color32::WHITE, hover)
    };
    let font = if lit { theme::bold(13.0) } else { theme::regular(13.0) };
    ui.painter().with_clip_rect(rect).text(egui::pos2(rect.left() + 38.0, rect.center().y), egui::Align2::LEFT_CENTER, text, font, color);
    if enabled { response } else { response.on_hover_text(not_ported) }
}

/// The entries of the history menu that open a screen already ported.
enum HistoryEntry {
    Trophies,
    Transfers,
    Scorers,
    Assists,
    Champions,
    ClubRanking,
    HeadToHead,
    TeamOfRound,
    TeamOfYear,
    NationalRanking,
    GoldenBall,
}

