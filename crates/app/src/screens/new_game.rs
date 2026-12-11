//! The new game: "Configurações iniciais" (`a.hU`), then "Adicionar técnico humano" (`a.bV`).
//! The settings screen reads the teams of the data packs (`p.dd()` on the Patches screen's
//! database instead of the game folder's team files); "Iniciar Jogo" makes the world
//! (`p.dg()`); the coach screen hires the human coaches and starts the career (`bV.AB()`).
//! The parts of the original's new game not ported yet stay on screen, disabled.

use std::sync::{Arc, mpsc};

use brasfoot_i18n::{Translator, args};
use brasfoot_model::countries;
use brasfoot_model::ids::{ClubId, CountryId};
use brasfoot_model::options::GameOptions;
use brasfoot_simulation::new_game::{NewGame, coach_screen_divisions};
use eframe::egui::{self, Color32, RichText, Stroke};

use crate::Navigation;
use crate::career::{Career, CareerError};
use crate::game_files::GameFiles;
use crate::motion;
use crate::patches::Loaded;
use crate::glyphs;
use crate::screens::{menu, widgets};
use crate::theme;
use crate::screens::controls;

/// The first seasons a career can start in. The original offers 2022 and 2023; the same
/// choice four years later (`tournament_cycles`), so the national teams' tournaments fall in
/// the years they are really played. Other years would put a tournament in the first season
/// without its qualifiers (a Euro in season 1 has no entrants), which the original never does.
const START_YEARS: [i32; 2] = [2026, 2027];
/// 2027 is selected at first, matching the 2027 squads.
const DEFAULT_START_YEAR: usize = 1;

/// What the screen is doing.
enum Step {
    /// Waiting for the data sources to be read.
    Waiting,
    /// No data source downloaded.
    NoData,
    /// Reading the team files.
    Loading(mpsc::Receiver<(NewGame, GameOptions)>),
    Settings(Settings),
    /// Making the world.
    Creating(mpsc::Receiver<Result<Career, CareerError>>, Settings),
    Coach(Box<CoachStep>),
}

/// The choices of `a.hU`.
struct Settings {
    new_game: NewGame,
    options: GameOptions,
    /// `afA`: the index of the first season in `START_YEARS`.
    year: usize,
    error: Option<String>,
}

/// Not in the original: the settings' choices while the Editor, opened from them, is on screen;
/// put back on the leagues read again when it closes.
struct Kept {
    countries: Vec<i32>,
    options: GameOptions,
    year: usize,
}

/// The state of `a.bV`.
struct CoachStep {
    career: Career,
    /// `ue`: the country shown, an index of the league countries.
    country: usize,
    /// `Bu`: the clubs of each division without a human coach.
    divisions: Vec<Vec<ClubId>>,
    /// Not in the original, which shows a list for each division: the division shown.
    division: usize,
    /// `zu` and the division it was picked from.
    chosen: Option<(usize, ClubId)>,
    /// `By` and `Bt`: a club of the division shown, drawn at the start.
    random: Option<ClubId>,
    random_on: bool,
    /// `uf`
    name: String,
    /// `BD`: a country id.
    nationality: i32,
    friendly_tournament: bool,
    error: Option<String>,
}

pub struct NewGameScreen {
    step: Step,
    kept: Option<Kept>,
}

/// A country's name from the catalog.
pub fn country_name(t: &Translator, id: i32) -> String {
    let code = countries::country(id).map(|c| c.code.to_lowercase()).unwrap_or_default();
    t.text(&format!("country-{code}"), None)
}

fn flag(ui: &mut egui::Ui, files: &GameFiles, id: i32, size: f32) {
    if let Some(uri) = files.jar_image(ui.ctx(), &format!("aflags/{id}.png")) {
        ui.add(egui::Image::new(uri).fit_to_exact_size(egui::vec2(size, size)));
    } else {
        ui.add_space(size);
    }
}

/// A crest by team file, or a blank place of its size.
fn crest_of(ui: &mut egui::Ui, files: &GameFiles, file_ref: &str, size: f32) {
    if let Some(uri) = files.crest(ui.ctx(), file_ref) {
        ui.add(egui::Image::new(uri).fit_to_exact_size(egui::vec2(size, size)));
    } else {
        ui.add_space(size);
    }
}

/// A labelled check box; disabled ones explain that the part is not ported yet.
fn labelled_check(ui: &mut egui::Ui, t: &Translator, text: &str, value: &mut bool, enabled: bool) {
    ui.horizontal(|ui| {
        let r = menu::check(ui, *value, enabled);
        ui.add_space(4.0);
        let label = ui.add(egui::Label::new(RichText::new(text).size(13.0).color(if enabled { theme::TEXT } else { theme::MUTED })).sense(egui::Sense::click()));
        if enabled && (r.clicked() || label.clicked()) {
            *value = !*value;
        }
        if !enabled {
            let tip = t.text("initial-settings-not-ported", None);
            r.on_hover_text(&tip);
            label.on_hover_text(tip);
        }
    });
}

impl NewGameScreen {
    /// Waits for the data sources (the Patches screen) to be read, then makes the team files of
    /// their database.
    pub fn new(_files: &GameFiles) -> Self {
        NewGameScreen { step: Step::Waiting, kept: None }
    }

    /// Back from the Editor: the leagues read again (it may have changed them), the choices kept.
    pub fn reload(&mut self) {
        if let Step::Settings(s) = &self.step {
            let countries = s.new_game.leagues.iter().filter(|l| l.selected).map(|l| l.country).collect();
            self.kept = Some(Kept { countries, options: s.options.clone(), year: s.year });
            self.step = Step::Waiting;
        }
    }

    /// `p.dd()` on the database's clubs and league configurations, with the game folder's options.
    fn load(loaded: Arc<Loaded>, dir: std::path::PathBuf) -> mpsc::Receiver<(NewGame, GameOptions)> {
        let (tx, rx) = mpsc::channel();
        let load = move || {
            let (teams, configs, _) = brasfoot_datapack::database::to_templates(&loaded.database.content);
            let path = dir.join("options.bcf");
            let mut options = brasfoot_persistence::game_data::read_options(&path);
            // not the game's 0 ("Não"): without the game's options a new career warns a month
            // before a contract ends (eg.qr())
            if !path.exists() {
                options.contract_end_warning = 2;
            }
            let mut new_game = NewGame::new(teams, configs);
            // a.hU: Brazil is the league chosen at first
            for l in &mut new_game.leagues {
                l.selected = l.country == 29;
            }
            if !new_game.leagues.iter().any(|l| l.selected) && !new_game.leagues.is_empty() {
                new_game.leagues[0].selected = true;
            }
            (new_game, options)
        };

        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let _ = tx.send(load());
        });

        #[cfg(target_arch = "wasm32")]
        {
            let _ = tx.send(load());
        }

        rx
    }

    pub fn show(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> Navigation {
        let mut navigation = Navigation::Stay;
        // what the background work finished
        let step = std::mem::replace(&mut self.step, Step::Loading(mpsc::channel().1));
        self.step = match step {
            Step::Waiting if files.patches.ready() => match files.patches.loaded() {
                Some(loaded) => Step::Loading(Self::load(loaded, files.dir.clone())),
                None => Step::NoData,
            },
            Step::Loading(rx) => match rx.try_recv() {
                Ok((mut new_game, mut options)) => {
                    let mut year = DEFAULT_START_YEAR;
                    if let Some(kept) = self.kept.take() {
                        for i in 0..new_game.leagues.len() {
                            let country = new_game.leagues[i].country;
                            new_game.leagues[i].selected = kept.countries.contains(&country) && !new_game.unported_format(country);
                        }
                        (options, year) = (kept.options, kept.year);
                    }
                    Step::Settings(Settings { new_game, options, year, error: None })
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.ctx().request_repaint();
                    Step::Loading(rx)
                }
                Err(mpsc::TryRecvError::Disconnected) => Step::NoData,
            },
            Step::Creating(rx, settings) => match rx.try_recv() {
                Ok(Ok(career)) => Step::Coach(Box::new(CoachStep::new(career))),
                Ok(Err(CareerError::NotPortedYet(what) | CareerError::Read(what))) => {
                    Step::Settings(Settings { error: Some(t.text("status-not-ported", Some(&args([("what", what)])))), ..settings })
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.ctx().request_repaint();
                    Step::Creating(rx, settings)
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    Step::Settings(Settings { error: Some("Erro ao criar carreira".to_string()), ..settings })
                }
            },
            other => other,
        };
        let width = 1000.0;
        menu::page(ui, width, |ui| {
            let mut next = None;
            match &mut self.step {
                Step::Waiting | Step::Loading(_) => {
                    waiting(ui, &t.text("initial-settings-loading", None));
                }
                Step::NoData => match no_data(ui, t) {
                    SettingsAction::Back => navigation = Navigation::Opening,
                    SettingsAction::Start => navigation = Navigation::Patches,
                    SettingsAction::Stay | SettingsAction::ConfigureLeague(_) | SettingsAction::ConfigureStates => {}
                },
                Step::Creating(..) => {
                    waiting(ui, &t.text("add-human-coach-creating", None));
                }
                Step::Settings(settings) => match settings.show(ui, t, files) {
                    SettingsAction::Stay => {}
                    SettingsAction::Back => navigation = Navigation::Opening,
                    SettingsAction::Start => next = Some(settings.start(files)),
                    SettingsAction::ConfigureLeague(code) => navigation = Navigation::EditorNationalLeague(code),
                    SettingsAction::ConfigureStates => navigation = Navigation::EditorStateLeague("SP".to_owned()),
                },
                Step::Coach(coach) => {
                    if let Some(career) = coach.show(ui, t, files) {
                        navigation = Navigation::OpenCareer(career);
                    }
                }
            }
            if let Some(rx) = next
                && let Step::Settings(settings) = std::mem::replace(&mut self.step, Step::Loading(mpsc::channel().1))
            {
                self.step = Step::Creating(rx, settings);
            }
        });
        if matches!(self.step, Step::Waiting | Step::Loading(_) | Step::Creating(..)) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
        }
        navigation
    }
}

/// No data source downloaded: back, or Start for the Patches screen.
fn no_data(ui: &mut egui::Ui, t: &Translator) -> SettingsAction {
    let mut action = SettingsAction::Stay;
    if menu::header(ui, t, &t.text("new-game-no-data", None), &t.text("new-game-no-data-detail", None), true) {
        action = SettingsAction::Back;
    }
    if controls::button(ui, &t.text("new-game-open-patches", None), controls::Kind::Primary, true).clicked() {
        action = SettingsAction::Start;
    }
    action
}

fn waiting(ui: &mut egui::Ui, text: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space((ui.available_height() / 2.0 - 30.0).max(120.0));
        ui.add(egui::Spinner::new().size(28.0).color(theme::ACCENT));
        ui.add_space(8.0);
        ui.label(RichText::new(text).size(14.0).color(theme::MUTED));
    });
}

enum SettingsAction {
    Stay,
    Back,
    Start,
    ConfigureLeague(String),
    ConfigureStates,
}

impl Settings {
    /// `bW.oq()` without its message: the leagues chosen and the world made in the background.
    fn start(&mut self, files: &GameFiles) -> mpsc::Receiver<Result<Career, CareerError>> {
        let options = self.options.clone();
        let year = START_YEARS[self.year.min(START_YEARS.len() - 1)];
        let new_game = self.new_game.clone();
        let files = GameFiles::locate_at(&files.dir);
        let (tx, rx) = mpsc::channel();
        let create = move || Career::create(&new_game, &options, year, &files);

        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let _ = tx.send(create());
        });

        #[cfg(target_arch = "wasm32")]
        {
            let _ = tx.send(create());
        }

        rx
    }

    /// Not in the original's layout: the national leagues on the left; the competitions and the
    /// career's rules on the right; both columns as tall, and the start under the right edge.
    fn show(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> SettingsAction {
        let mut action = SettingsAction::Stay;
        if menu::header(ui, t, &t.text("initial-settings-title", None), &t.text("initial-settings-subtitle", None), true) {
            action = SettingsAction::Back;
        }
        let full = ui.available_width();
        let gap = 16.0;
        if full >= 760.0 {
            let right_width = ((full - gap) / 2.0).floor();
            let left_width = full - gap - right_width;
            let top = ui.cursor().min;
            // the right column first: the leagues' column is as tall
            let room = egui::Rect::from_min_size(egui::pos2(top.x + left_width + gap, top.y), egui::vec2(right_width, 4000.0));
            let right = ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| self.right_column(ui, t));
            if right.inner {
                action = SettingsAction::ConfigureStates;
            }
            let height = right.response.rect.height();
            let room = egui::Rect::from_min_size(top, egui::vec2(left_width, height));
            if let Some(code) = ui.scope_builder(egui::UiBuilder::new().max_rect(room), |ui| self.leagues_panel(ui, t, files, height)).inner {
                action = SettingsAction::ConfigureLeague(code);
            }
        } else {
            if let Some(code) = self.leagues_panel(ui, t, files, 420.0) {
                action = SettingsAction::ConfigureLeague(code);
            }
            ui.add_space(gap);
            if self.right_column(ui, t) {
                action = SettingsAction::ConfigureStates;
            }
        }
        ui.add_space(gap);
        // the error on the left, the start at the right edge of the panels
        ui.allocate_ui_with_layout(egui::vec2(full, 36.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::sized_button(ui, &t.text("initial-settings-button-start", None), controls::Kind::Primary, true, 160.0).clicked() {
                if self.new_game.leagues.iter().any(|l| l.selected) {
                    action = SettingsAction::Start;
                } else {
                    self.error = Some(t.text("initial-settings-error-no-league", None));
                }
            }
            if let Some(e) = &self.error {
                ui.add_space(12.0);
                ui.label(RichText::new(e).color(theme::TEXT_RED).size(13.0));
            }
        });
        ui.add_space(24.0);
        action
    }

    /// The national leagues (`JG`) in a panel `height` tall; the country code of a league to
    /// edit in the Editor.
    fn leagues_panel(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, height: f32) -> Option<String> {
        let frame = menu::panel();
        let inner = height - frame.total_margin().sum().y;
        frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_height(inner);
                self.leagues(ui, t, files)
            })
            .inner
    }

    /// The competitions and the career's rules, one panel each. True to edit the state leagues.
    fn right_column(&mut self, ui: &mut egui::Ui, t: &Translator) -> bool {
        let mut edit_states = false;
        menu::panel().show(ui, |ui| {
            ui.set_width(ui.available_width());
            menu::panel_title(ui, &t.text("initial-settings-section-competitions", None), |ui| {
                let button = controls::compact_button(ui, &t.text("initial-settings-edit-states", None), controls::Kind::Secondary, true);
                edit_states = button.on_hover_text(t.text("initial-settings-edit-states-tip", None)).clicked();
            });
            let o = &mut self.options;
            option_row(ui, &t.text("initial-settings-checkbox-play-states", None), &mut o.plays_state);
            option_row(ui, &t.text("initial-settings-checkbox-play-regionals", None), &mut o.plays_regionals);
            option_row(ui, &t.text("initial-settings-checkbox-club-cups", None), &mut o.plays_international_clubs);
            let on = o.plays_international_clubs;
            sub_option(ui, &t.text("initial-settings-prefs-default-groups", None), &mut o.default_international_groups, on);
            option_row(ui, &t.text("initial-settings-checkbox-national-teams", None), &mut o.plays_all_national_teams);
            let on = o.plays_all_national_teams;
            sub_option(ui, &t.text("initial-settings-prefs-real-cup", None), &mut o.use_real_cup_groups, on);
        });
        ui.add_space(12.0);
        menu::panel().show(ui, |ui| {
            ui.set_width(ui.available_width());
            menu::panel_title(ui, &t.text("initial-settings-section-rules", None), |_| {});
            let salary = [t.text("initial-settings-radio-monthly", None), t.text("initial-settings-radio-weekly", None)];
            let strength = [t.text("initial-settings-radio-individual", None), t.text("initial-settings-radio-classic", None)];
            let coach = [t.text("initial-settings-auto-coach-allowed", None), t.text("initial-settings-auto-coach-off", None)];
            let years: Vec<String> = START_YEARS.iter().map(|y| y.to_string()).collect();
            // every row's choices as wide, so they line up
            let width = [&salary[..], &strength[..], &coach[..], &years[..]].iter().map(|c| controls::segment_width(ui, c)).fold(0.0, f32::max);
            if let Some(i) = rule_row(ui, &t.text("initial-settings-section-salary", None), &t.text("initial-settings-salary-tip", None), &salary, if self.options.monthly_salary { 0 } else { 1 }, width) {
                self.options.monthly_salary = i == 0;
            }
            rule_divider(ui);
            if let Some(i) = rule_row(ui, &t.text("initial-settings-section-strength", None), &t.text("initial-settings-strength-tip", None), &strength, if self.options.individual_skills { 0 } else { 1 }, width) {
                self.options.individual_skills = i == 0;
            }
            rule_divider(ui);
            if let Some(i) = rule_row(ui, &t.text("initial-settings-section-auto-coach", None), &t.text("initial-settings-auto-coach-tip", None), &coach, if self.options.auto_coach_allowed { 0 } else { 1 }, width) {
                self.options.auto_coach_allowed = i == 0;
            }
            rule_divider(ui);
            if let Some(i) = rule_row(ui, &t.text("initial-settings-section-start-season", None), &t.text("initial-settings-start-season-tip", None), &years, self.year, width) {
                self.year = i;
            }
        });
        edit_states
    }

    /// The national leagues (`JG`): play, country, teams, and a pencil to edit one in the
    /// Editor (the original's "configurar", for the league selected).
    fn leagues(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> Option<String> {
        let mut toggle_all = false;
        let available = |ng: &NewGame, l: &brasfoot_simulation::new_game::LeagueChoice| !ng.unported_format(l.country);
        let all_on = self.new_game.leagues.iter().filter(|l| available(&self.new_game, l)).all(|l| l.selected);
        menu::panel_title(ui, &t.text("initial-settings-section-leagues", None), |ui| {
            // f.bi(): every league, or none
            let key = if all_on { "initial-settings-select-none" } else { "initial-settings-select-all" };
            toggle_all = controls::compact_button(ui, &t.text(key, None), controls::Kind::Secondary, true).clicked();
        });
        if toggle_all {
            for i in 0..self.new_game.leagues.len() {
                let on = !all_on && available(&self.new_game, &self.new_game.leagues[i]);
                self.new_game.leagues[i].selected = on;
            }
            self.error = None;
        }
        let chosen = self.new_game.leagues.iter().filter(|l| l.selected).count();
        ui.label(RichText::new(t.text("initial-settings-leagues-chosen", Some(&args([("count", chosen)])))).size(12.0).color(theme::MUTED));
        ui.add_space(6.0);
        let mut edit = None;
        egui::ScrollArea::vertical().id_salt("leagues").max_height(ui.available_height()).auto_shrink([false, false]).show(ui, |ui| {
            for i in 0..self.new_game.leagues.len() {
                let l = &self.new_game.leagues[i];
                let (country, teams, selected) = (l.country, l.teams, l.selected);
                let on = available(&self.new_game, l);
                let row_rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(ui.available_width(), 32.0));
                let row = ui.interact(row_rect, ui.auto_id_with(("league", i)), if on { egui::Sense::click() } else { egui::Sense::hover() });
                if row.hovered() {
                    ui.painter().rect_filled(row_rect, 6.0, theme::HOVER);
                }
                let mut toggled = false;
                let mut pencil = false;
                ui.scope_builder(egui::UiBuilder::new().max_rect(row_rect.shrink2(egui::vec2(8.0, 0.0))), |ui| {
                    ui.horizontal_centered(|ui| {
                        toggled = menu::check(ui, selected, on).clicked();
                        ui.add_space(8.0);
                        flag(ui, files, country, 18.0);
                        ui.add_space(2.0);
                        ui.label(RichText::new(country_name(t, country)).size(13.0).color(if on { theme::TEXT } else { theme::MUTED }));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if on {
                                let tip = t.text("initial-settings-edit-league", Some(&args([("country", country_name(t, country))])));
                                pencil = edit_icon(ui, row.hovered()).on_hover_text(tip).clicked();
                                ui.add_space(6.0);
                            }
                            let teams = t.text("initial-settings-teams-count", Some(&args([("count", teams)])));
                            ui.label(RichText::new(teams).size(12.0).color(theme::MUTED));
                        });
                    });
                });
                ui.allocate_rect(row_rect, egui::Sense::hover());
                if !on {
                    row.on_hover_text(t.text("initial-settings-league-not-ported", None));
                    continue;
                }
                if pencil {
                    edit = brasfoot_datapack::codes::country_code(country).map(str::to_owned);
                } else if toggled || row.clicked() {
                    self.new_game.leagues[i].selected = !selected;
                    self.error = None;
                }
            }
        });
        edit
    }
}

/// Not in the original: a competition to play, on its own row.
fn option_row(ui: &mut egui::Ui, text: &str, value: &mut bool) {
    ui.add_space(4.0);
    menu::check_row(ui, value, text, true);
    ui.add_space(4.0);
}

/// Not in the original, which has them in a window ("Preferências"): an option of the
/// competition above, indented under it, off while the competition is not played.
fn sub_option(ui: &mut egui::Ui, text: &str, value: &mut bool, enabled: bool) {
    ui.horizontal(|ui| {
        ui.add_space(26.0);
        let r = menu::check(ui, *value, enabled);
        ui.add_space(4.0);
        let color = if enabled { theme::MUTED } else { theme::MUTED.gamma_multiply(0.6) };
        let label = ui.add(egui::Label::new(RichText::new(text).size(12.0).color(color)).sense(if enabled { egui::Sense::click() } else { egui::Sense::hover() }));
        if enabled && (r.clicked() || label.clicked()) {
            *value = !*value;
        }
    });
    ui.add_space(4.0);
}

/// A pencil to open a league in the Editor: faint, lit on its row or under the mouse.
fn edit_icon(ui: &mut egui::Ui, row_hovered: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), egui::Sense::click());
    let hot = response.hovered();
    if hot {
        ui.painter().rect_filled(rect, 6.0, theme::CARD_HOVER);
    }
    let color = if hot { theme::TEXT } else if row_hovered { theme::MUTED } else { theme::GRID };
    widgets::paint_icon(ui.painter(), rect.shrink(5.0), glyphs::EDIT, color);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Not in the original: a rule of the career on one row: its name with an info mark that
/// explains it on the mouse, the choices on the right, each `width` wide. The index clicked.
fn rule_row(ui: &mut egui::Ui, label: &str, tip: &str, choices: &[String], selected: usize, width: f32) -> Option<usize> {
    let mut clicked = None;
    let row = ui.available_width();
    ui.allocate_ui_with_layout(egui::vec2(row, 36.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(egui::vec2(row, 36.0));
        let name = ui.add(egui::Label::new(RichText::new(label).font(theme::bold(13.0)).color(theme::TEXT)).sense(egui::Sense::hover()));
        ui.add_space(2.0);
        let info = widgets::icon_glyph(ui, glyphs::INFO, 14.0, theme::MUTED);
        for r in [name, info] {
            r.on_hover_ui(|ui| {
                ui.set_max_width(340.0);
                ui.label(RichText::new(tip).size(12.5));
            });
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // the choices from the right edge, in their order
            let total = width * choices.len() as f32 + 4.0 * (choices.len() as f32 - 1.0);
            ui.allocate_ui_with_layout(egui::vec2(total, 30.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                clicked = controls::segmented_at(ui, choices, selected, width);
            });
        });
    });
    clicked
}

fn rule_divider(ui: &mut egui::Ui) {
    let rect = ui.available_rect_before_wrap();
    let y = rect.top() + 3.0;
    ui.painter().line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], Stroke::new(1.0, theme::BORDER));
    ui.add_space(6.0);
}

impl CoachStep {
    fn new(mut career: Career) -> Self {
        let mut step = CoachStep {
            divisions: Vec::new(),
            division: 0,
            chosen: None,
            random: None,
            random_on: false,
            name: String::new(),
            nationality: 29,
            friendly_tournament: false,
            error: None,
            country: 0,
            career: {
                career.world.game.interactive = true;
                career
            },
        };
        step.show_country(0);
        step
    }

    fn league_countries(&self) -> Vec<CountryId> {
        self.career.world.game.league_countries.clone()
    }

    /// `bV.os()` and `ot()`: the country's divisions; its first division is shown, no club
    /// picked yet.
    fn show_country(&mut self, index: usize) {
        self.country = index;
        let Some(&country) = self.league_countries().get(index) else { return };
        self.divisions = coach_screen_divisions(&mut self.career.world, country);
        self.division = self.divisions.iter().position(|d| !d.is_empty()).unwrap_or(0);
        self.chosen = None;
        self.random_on = false;
        self.random = None;
    }

    /// Not in the original (`bV.ol()` draws a division too): one club of the division shown.
    fn draw_random(&mut self) {
        let Some(clubs) = self.divisions.get(self.division).filter(|c| !c.is_empty()) else { return };
        let i = self.career.runtime.rng.fresh_int(clubs.len() as i32) as usize;
        self.random = Some(clubs[i]);
    }

    /// `bV.oo()`
    fn validate(&self, t: &Translator) -> Option<String> {
        let name = self.name.trim();
        let length = name.chars().count();
        if self.chosen.is_none() && !self.random_on {
            Some(t.text("add-human-coach-error-no-team", None))
        } else if name.is_empty() {
            Some(t.text("add-human-coach-error-name-empty", None))
        } else if length < 2 {
            Some(t.text("add-human-coach-error-name-short", None))
        } else if length > 35 {
            Some(t.text("add-human-coach-error-name-long", None))
        } else {
            None
        }
    }

    /// `bV.or()`: the coach takes the drawn club or the chosen one.
    fn hire(&mut self) {
        if self.random_on && self.random.is_none() {
            self.draw_random();
        }
        let club = if self.random_on { self.random } else { self.chosen.map(|(_, c)| c) };
        if let Some(club) = club {
            let name = self.name.trim().to_owned();
            self.career.add_human_coach(club, &name, self.nationality);
        }
    }

    /// Not in the original's layout, which has a list for each division and "Adicionar e incluir
    /// outro" (a second human coach, which the rest of the game does not handle): the country,
    /// then the division, then the club or a random one of it, on the left; the coach and the
    /// club taken on the right.
    fn show(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles) -> Option<Career> {
        let start;
        menu::header(ui, t, &t.text("add-human-coach-title", None), &t.text("add-human-coach-subtitle", None), false);
        let full = ui.available_width();
        let gap = 16.0;
        // the window's room less the header, but no taller than a big division needs: on a large
        // screen the panels do not stretch over empty space
        let height = (ui.ctx().content_rect().height() - 150.0).clamp(440.0, 640.0);
        if full >= 900.0 {
            // two columns as tall: the clubs on the left; the coach and the start on the right,
            // the start's bottom on the clubs' panel's bottom
            let right_width = 340.0;
            let left_width = full - gap - right_width;
            let top = ui.cursor().min;
            let left = egui::Rect::from_min_size(top, egui::vec2(left_width, height));
            ui.scope_builder(egui::UiBuilder::new().max_rect(left), |ui| self.club_steps(ui, t, files, height));
            let right = egui::Rect::from_min_size(egui::pos2(top.x + left_width + gap, top.y), egui::vec2(right_width, height));
            start = ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| self.coach_panel(ui, t, files, Some(height))).inner;
        } else {
            self.club_steps(ui, t, files, height);
            ui.add_space(gap);
            start = self.coach_panel(ui, t, files, None);
        }
        ui.add_space(24.0);
        if start {
            let mut career = std::mem::replace(&mut self.career, Career::empty());
            if self.friendly_tournament {
                // bV.pl(): the friendly tournament's screen (a.jH) comes before the first day
                career.world.mods.pre_season = Some(brasfoot_model::mods::PreSeason { friendlies: false, new_season: false });
            }
            match career.begin() {
                Ok(()) => return Some(career),
                Err(e) => {
                    self.error = Some(e);
                    self.career = career;
                }
            }
        }
        None
    }

    /// The country, the division and the club, each a step.
    fn club_steps(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, height: f32) {
        let frame = menu::panel();
        let inner = height - frame.total_margin().sum().y;
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(inner);
            // 1. the country
            step_title(ui, 1, &t.text("add-human-coach-label-country", None));
            let countries = self.league_countries();
            let mut picked_country = None;
            let id = countries.get(self.country).map(|&c| self.career.world.country(c).country).unwrap_or(-1);
            ui.horizontal(|ui| {
                flag(ui, files, id, 22.0);
                ui.add_space(4.0);
                egui::ComboBox::from_id_salt("coach-country").width(300.0).height(300.0).selected_text(country_name(t, id)).show_ui(ui, |ui| {
                    for (i, &c) in countries.iter().enumerate() {
                        let cid = self.career.world.country(c).country;
                        ui.horizontal(|ui| {
                            flag(ui, files, cid, 16.0);
                            if ui.selectable_label(i == self.country, country_name(t, cid)).clicked() {
                                picked_country = Some(i);
                            }
                        });
                    }
                });
            });
            if let Some(i) = picked_country {
                self.show_country(i);
            }
            ui.add_space(16.0);
            // 2. the division
            step_title(ui, 2, &t.text("add-human-coach-label-division-step", None));
            let shown: Vec<usize> = (0..self.divisions.len()).filter(|&d| !self.divisions[d].is_empty()).collect();
            let names: Vec<String> = shown.iter().map(|&d| t.text("add-human-coach-label-division", Some(&args([("division", (d + 1).to_string())])))).collect();
            let at = shown.iter().position(|&d| d == self.division).unwrap_or(0);
            if let Some(i) = controls::segmented(ui, &names, at) {
                self.division = shown[i];
                self.random = None;
                if self.chosen.is_some_and(|(d, _)| d != self.division) {
                    self.chosen = None;
                }
            }
            ui.add_space(16.0);
            // 3. the club, or a random one
            step_title(ui, 3, &t.text("add-human-coach-label-team-step", None));
            let clubs = self.divisions.get(self.division).cloned().unwrap_or_default();
            let mut picked: Option<Option<ClubId>> = None;
            egui::ScrollArea::vertical().id_salt("coach-clubs").auto_shrink([false, false]).max_height(ui.available_height()).show(ui, |ui| {
                // as many columns as fit, the cards stretched to the edge
                let gap = 8.0;
                let full = ui.available_width() - 2.0;
                let columns = ((full + gap) / (160.0 + gap)).floor().max(1.0);
                let card = egui::vec2((full - gap * (columns - 1.0)) / columns, 52.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
                    let random = club_card(ui, files, None, &t.text("add-human-coach-random-card", None), self.random_on, card);
                    if random.clicked() {
                        picked = Some(None);
                    }
                    random.on_hover_text(t.text("add-human-coach-random-tip", None));
                    for &c in &clubs {
                        let club = self.career.world.club(c);
                        let on = !self.random_on && self.chosen.is_some_and(|(_, x)| x == c);
                        if club_card(ui, files, Some(&club.file_ref), &club.name, on, card).clicked() {
                            picked = Some(Some(c));
                        }
                    }
                });
            });
            match picked {
                Some(Some(c)) => {
                    // bV.cW(int), bV.ou()
                    self.chosen = Some((self.division, c));
                    self.random_on = false;
                    self.error = None;
                }
                Some(None) => {
                    self.random_on = true;
                    self.random = None;
                    self.chosen = None;
                    self.error = None;
                }
                None => {}
            }
        });
    }

    /// The coach's name and nationality, the club taken and the start. True to start.
    /// With `height`, the start at the bottom of a column that tall.
    fn coach_panel(&mut self, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, height: Option<f32>) -> bool {
        let mut start = false;
        let top = ui.cursor().min.y;
        // the club taken
        menu::panel().show(ui, |ui| {
            ui.set_width(ui.available_width());
            menu::field_label(ui, &t.text("add-human-coach-label-selected-team", None));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.set_min_height(48.0);
                if self.random_on {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), 20.0, theme::CARD);
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "?", theme::bold(22.0), theme::STAR);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(t.text("add-human-coach-selected-random", None)).font(theme::bold(17.0)));
                        let division = t.text("add-human-coach-label-division", Some(&args([("division", (self.division + 1).to_string())])));
                        ui.label(RichText::new(division).size(12.0).color(theme::MUTED));
                    });
                } else if let Some((d, c)) = self.chosen {
                    let club = self.career.world.club(c);
                    crest_of(ui, files, &club.file_ref, 44.0);
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&club.name).font(theme::bold(17.0)));
                        let division = t.text("add-human-coach-label-division", Some(&args([("division", (d + 1).to_string())])));
                        ui.label(RichText::new(division).size(12.0).color(theme::MUTED));
                    });
                } else {
                    ui.label(RichText::new(t.text("add-human-coach-none-yet", None)).size(13.0).color(theme::MUTED));
                }
            });
        });
        ui.add_space(12.0);
        menu::panel().show(ui, |ui| {
            ui.set_width(ui.available_width());
            menu::panel_title(ui, &t.text("add-human-coach-section-coach", None), |_| {});
            let width = ui.available_width();
            menu::field_label(ui, &t.text("add-human-coach-label-name", None));
            ui.add(egui::TextEdit::singleline(&mut self.name).desired_width(width).char_limit(40).font(theme::regular(14.0)).margin(egui::vec2(10.0, 8.0)));
            ui.add_space(12.0);
            menu::field_label(ui, &t.text("add-human-coach-label-nationality", None));
            let mut nationality = self.nationality;
            ui.horizontal(|ui| {
                flag(ui, files, nationality, 20.0);
                ui.add_space(4.0);
                egui::ComboBox::from_id_salt("coach-nationality").width(width - 32.0).height(260.0).selected_text(country_name(t, nationality)).show_ui(ui, |ui| {
                    let mut all: Vec<(String, i32)> = countries::COUNTRIES.iter().map(|c| (country_name(t, c.id), c.id)).collect();
                    all.sort_by(|a, b| collate(&a.0).cmp(&collate(&b.0)));
                    for (name, id) in all {
                        ui.horizontal(|ui| {
                            flag(ui, files, id, 16.0);
                            if ui.selectable_label(id == nationality, name).clicked() {
                                nationality = id;
                            }
                        });
                    }
                });
            });
            self.nationality = nationality;
            ui.add_space(14.0);
            labelled_check(ui, t, &t.text("add-human-coach-friendly-tournament", None), &mut self.friendly_tournament, true);
        });
        ui.add_space(12.0);
        if let Some(e) = &self.error {
            menu::error(ui, e);
        }
        if let Some(height) = height {
            let used = ui.cursor().min.y - top;
            ui.add_space((height - used - 32.0).max(0.0));
        }
        // the whole column's width, under the panels
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 32.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let width = ui.available_width();
            if controls::sized_button(ui, &t.text("add-human-coach-button-start", None), controls::Kind::Primary, true, width).clicked() {
                // bV.oq(), then bV.pl() (the friendly tournament of a.jH) or bV.AB()
                match self.validate(t) {
                    None => {
                        self.hire();
                        start = true;
                    }
                    Some(e) => self.error = Some(e),
                }
            }
        });
        start
    }
}

/// A step's number in a circle and its title.
fn step_title(ui: &mut egui::Ui, number: usize, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 11.0, theme::ACCENT);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, number.to_string(), theme::bold(12.0), Color32::WHITE);
        ui.add_space(4.0);
        ui.label(RichText::new(text).font(theme::bold(14.0)));
    });
    ui.add_space(8.0);
}

/// A club to pick (its crest and name), or the random one (no crest, a question mark).
fn club_card(ui: &mut egui::Ui, files: &GameFiles, crest: Option<&str>, name: &str, on: bool, size: egui::Vec2) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let hover = motion::toward(ui.ctx(), response.id, response.hovered(), motion::HOVER);
    let fill = if on { theme::SELECTION } else { motion::mix(theme::CARD, theme::HOVER, hover) };
    let p = ui.painter();
    p.rect_filled(rect, 8.0, fill);
    p.rect_stroke(rect, 8.0, Stroke::new(if on { 2.0 } else { 1.0 }, if on { theme::ACCENT } else { theme::BORDER }), egui::StrokeKind::Inside);
    let icon = egui::Rect::from_center_size(egui::pos2(rect.left() + 26.0, rect.center().y), egui::vec2(32.0, 32.0));
    match crest.and_then(|c| files.crest(ui.ctx(), c)) {
        Some(uri) => {
            egui::Image::new(uri).fit_to_exact_size(icon.size()).paint_at(ui, icon);
        }
        None => {
            p.circle_filled(icon.center(), 15.0, theme::PANEL_HIGH);
            p.text(icon.center(), egui::Align2::CENTER_CENTER, if crest.is_none() { "?" } else { "" }, theme::bold(17.0), theme::STAR);
        }
    }
    let room = egui::Rect::from_min_max(egui::pos2(rect.left() + 48.0, rect.top()), egui::pos2(rect.right() - 6.0, rect.bottom()));
    let mut job = egui::text::LayoutJob::simple(name.to_owned(), theme::bold(12.5), theme::TEXT, room.width());
    job.wrap.max_rows = 2;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(egui::pos2(room.left(), room.center().y - galley.size().y / 2.0), galley, theme::TEXT);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A name for sorting by the reader's alphabet: accents fold onto their letter.
pub fn collate(name: &str) -> String {
    name.chars()
        .flat_map(|c| {
            let base = match c {
                'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'a',
                'é' | 'è' | 'ê' | 'ë' | 'É' | 'È' | 'Ê' | 'Ë' => 'e',
                'í' | 'ì' | 'î' | 'ï' | 'Í' | 'Ì' | 'Î' | 'Ï' => 'i',
                'ó' | 'ò' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'o',
                'ú' | 'ù' | 'û' | 'ü' | 'Ú' | 'Ù' | 'Û' | 'Ü' => 'u',
                'ç' | 'Ç' => 'c',
                other => other,
            };
            base.to_lowercase()
        })
        .collect()
}
