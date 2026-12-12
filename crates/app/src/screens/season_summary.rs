//! Not in the game: the season's summary when it ends, before the new season. The original shows
//! its season-end screen (`a.cR`, the tables) and the mod its awards ceremony; this gathers in
//! one window the human club's season, the world's best (the mod's awards, `Temporada`), the
//! team of the year and every competition's champion. "Iniciar nova temporada" goes on as the
//! main screen's day button does at a season's end (`f.aa()`).

use brasfoot_i18n::{Translator, args, labels};
use brasfoot_model::ids::{ClubId, CompetitionId, PlayerId};
use brasfoot_model::world::World;
use brasfoot_systems::awards::coaches::{self, CoachCandidate};
use brasfoot_systems::awards::season::{Candidate, Season};
use eframe::egui::{self, Color32, RichText, Stroke, vec2};

use crate::game_files::GameFiles;
use crate::screens::awards::{self, Picked};
use crate::screens::career::CareerScreen;
use crate::screens::{controls, modkit};
use crate::screens::modkit::{GOLD, GOLD_DARK};
use crate::screens::widgets;
use crate::{glyphs, motion, theme, view};

const SIZE: egui::Vec2 = vec2(1120.0, 720.0);
/// The room between the cards of the grid, and inside each.
const GAP: f32 = 12.0;
const PAD: f32 = 12.0;
/// The row of the buttons at the bottom.
const FOOTER: f32 = 36.0;
const SILVER: Color32 = Color32::from_rgb(0xc8, 0xd0, 0xdc);
const BRONZE: Color32 = Color32::from_rgb(0xcd, 0x8a, 0x4c);

/// What the window shows, worked out once when the season ends.
pub struct SummaryState {
    season: Season,
    coaches: Vec<CoachCandidate>,
    club: Option<ClubSummary>,
    champions: Vec<Champion>,
    team: Vec<Picked>,
}

/// The human club's season.
struct ClubSummary {
    club: ClubId,
    league: Option<(CompetitionId, i32)>,
    wins: i32,
    draws: i32,
    losses: i32,
    goals_for: i32,
    goals_against: i32,
    titles: Vec<brasfoot_model::mods::SeasonTitle>,
    scorer: Option<(PlayerId, i32)>,
    assists: Option<(PlayerId, i32)>,
    best: Option<(PlayerId, f64)>,
}

/// A competition won this season.
struct Champion {
    competition: CompetitionId,
    champion: Option<ClubId>,
    runner_up: Option<ClubId>,
    international: bool,
}

/// What the choice of the window was.
pub enum SummaryAction {
    Stay,
    /// The window closed without starting the season.
    Close,
    /// "Ver cerimônia completa": the mod's awards window.
    Ceremony,
    /// "Iniciar nova temporada".
    NewSeason,
}

impl SummaryState {
    pub fn new(world: &World, t: &Translator) -> Self {
        let season = Season::current(world);
        let coaches = coaches::ranking(world, &season);
        let human = world.game.human_coaches.iter().find_map(|&c| world.coach(c).club_id);
        let club = human.map(|c| club_summary(world, &season, c));
        let team = season
            .team_of_the_year(world)
            .into_iter()
            .map(|(slot, c)| {
                let p = world.player(c.player);
                Picked { slot, name: p.name.clone(), club: awards::club_name(t, world, c), country: p.country }
            })
            .collect();
        SummaryState { champions: champions(world, season.season), season, coaches, club, team }
    }
}

fn club_summary(world: &World, season: &Season, club: ClubId) -> ClubSummary {
    let (mut wins, mut draws, mut losses, mut goals_for, mut goals_against) = (0, 0, 0, 0, 0);
    for m in view::club_matches(world, club) {
        let g = world.game_match(m);
        // the friendlies are left out
        if !g.played || g.competition.is_none() || g.competition == world.game.friendly {
            continue;
        }
        let (mine, theirs) = if g.home == Some(club) { (g.home_goals, g.away_goals) } else { (g.away_goals, g.home_goals) };
        goals_for += mine;
        goals_against += theirs;
        match mine.cmp(&theirs) {
            std::cmp::Ordering::Greater => wins += 1,
            std::cmp::Ordering::Equal => draws += 1,
            std::cmp::Ordering::Less => losses += 1,
        }
    }
    let id = world.club(club).id;
    let now = world.season();
    let mut scorer: Option<(PlayerId, i32)> = None;
    let mut assists: Option<(PlayerId, i32)> = None;
    let mut best: Option<(PlayerId, f64)> = None;
    for &p in &world.club(club).squad {
        let Some(k) = world.player(p).season_stats.iter().find(|k| k.season == now && k.club_id == id) else { continue };
        if k.goals > 0 && scorer.is_none_or(|(_, g)| k.goals > g) {
            scorer = Some((p, k.goals));
        }
        if k.assists > 0 && assists.is_none_or(|(_, a)| k.assists > a) {
            assists = Some((p, k.assists));
        }
        // the average of the rated games, five at least
        if k.rated_games >= 5 {
            let average = k.rating_sum / k.rated_games as f64;
            if best.is_none_or(|(_, r)| average > r) {
                best = Some((p, average));
            }
        }
    }
    ClubSummary {
        club,
        league: view::league_place(world, club),
        wins,
        draws,
        losses,
        goals_for,
        goals_against,
        titles: season.titles(club),
        scorer,
        assists,
        best,
    }
}

/// The competitions with a title of this season, the international ones first.
fn champions(world: &World, season: i32) -> Vec<Champion> {
    let g = &world.game;
    let international: Vec<CompetitionId> = [
        g.champions_league,
        g.europa_league,
        g.conference_league,
        g.libertadores,
        g.copa_sudamericana,
        g.caf_champions_league,
        g.afc_champions_league,
        g.concacaf_champions_cup,
        g.ofc_champions_league,
        g.super_cup_e,
        g.super_cup_d,
        g.intercontinental_cup,
        g.friendly_tournament,
    ]
    .into_iter()
    .flatten()
    .collect();
    let mut out: Vec<Champion> = view::competitions(world)
        .into_iter()
        .chain(international.iter().copied())
        .filter_map(|c| {
            let record = world.competition(c).titles.iter().find(|r| r.season == season)?;
            let champion = (record.champion >= 0).then(|| world.club_by_game_id(record.champion)).flatten();
            champion?;
            let runner_up = (record.runner_up >= 0).then(|| world.club_by_game_id(record.runner_up)).flatten();
            Some(Champion { competition: c, champion, runner_up, international: international.contains(&c) })
        })
        .collect();
    let mut seen = std::collections::HashSet::new();
    out.retain(|c| seen.insert(c.competition));
    // stable: the international ones first, each part in the tables' order
    out.sort_by_key(|c| !c.international);
    out
}

pub fn window(s: &mut CareerScreen, state: &SummaryState, ctx: &egui::Context, t: &Translator, files: &GameFiles) -> SummaryAction {
    let mut action = SummaryAction::Stay;
    let mut open = true;
    let world = &s.career.world;
    let frame = egui::Frame::new().fill(theme::PANEL).inner_margin(0);
    motion::dialog(ctx, "season-summary", &mut open, SIZE, frame, |ui, open| {
        hero(ui, t, files, world, state, open);
        // a grid: three columns of the same width, and the cards of a row with the same top and
        // bottom, whatever each one holds
        let area = ui.available_rect_before_wrap();
        ui.allocate_rect(area, egui::Sense::hover());
        let inner = egui::Rect::from_min_max(area.min + vec2(16.0, 14.0), area.max - vec2(16.0, 14.0));
        let footer = egui::Rect::from_min_max(egui::pos2(inner.left(), inner.bottom() - FOOTER), inner.max);
        let body = egui::Rect::from_min_max(inner.min, egui::pos2(inner.right(), footer.top() - GAP));
        let top = (body.height() * 0.56).clamp(250.0, 300.0);
        let rows = modkit::split_rows(body, &[top, 0.0], GAP);
        let upper = modkit::split_columns(rows[0], &[0.0, 0.0, 0.0], GAP);
        let lower = modkit::split_columns(rows[1], &[0.0, 0.0, 0.0], GAP);
        club_card(ui, upper[0], t, files, world, state);
        ballon_card(ui, upper[1], t, files, world, state);
        team_card(ui, upper[2], t, files, state);
        coach_card(ui, lower[0], t, files, world, state);
        prizes_card(ui, lower[1], t, files, world, state);
        champions_card(ui, lower[2], t, files, world, state);
        let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(footer).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if controls::button(&mut bar, &t.text("season-summary-ceremony", None), controls::Kind::Secondary, true).clicked() {
            action = SummaryAction::Ceremony;
        }
        bar.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("season-summary-new-season", None), controls::Kind::Primary, true).clicked() {
                action = SummaryAction::NewSeason;
            }
            ui.add_space(4.0);
            ui.label(RichText::new(t.text("season-summary-new-season-hint", None)).font(theme::regular(12.0)).color(theme::MUTED));
        });
    });
    if !open && matches!(action, SummaryAction::Stay) {
        action = SummaryAction::Close;
    }
    action
}

/// The banner: the season's year, the club and its titles.
fn hero(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, state: &SummaryState, open: &mut bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 120.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    // a dark navy band that warms to gold on the right
    let mut mesh = egui::Mesh::default();
    let left = Color32::from_rgb(0x0e, 0x17, 0x2b);
    let right = Color32::from_rgb(0x3a, 0x2f, 0x12);
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(2.0, GOLD_DARK));
    let x = rect.left() + 24.0;
    painter.text(egui::pos2(x, rect.top() + 26.0), egui::Align2::LEFT_CENTER, t.text("season-summary-kicker", None), theme::bold(12.0), GOLD);
    painter.text(egui::pos2(x, rect.top() + 60.0), egui::Align2::LEFT_CENTER, t.text("season-summary-title", Some(&args([("year", state.season.year)]))), theme::bold(30.0), Color32::WHITE);
    if let Some(c) = &state.club {
        let line = match c.league {
            Some((league, place)) => t.text("season-summary-league-place", Some(&args([("place", place.to_string()), ("league", widgets::competition_name(t, world, league))]))),
            None => world.club(c.club).name.clone(),
        };
        painter.text(egui::pos2(x, rect.top() + 94.0), egui::Align2::LEFT_CENTER, line, theme::regular(14.0), theme::TEXT);
        // the crest and the titles on the right
        let crest_rect = egui::Rect::from_center_size(egui::pos2(rect.right() - 90.0, rect.center().y), vec2(78.0, 78.0));
        widgets::paint_club_badge(ui, files, world, c.club, crest_rect);
        let mut tx = crest_rect.left() - 16.0;
        for title in c.titles.iter().filter(|t| !t.runner_up).take(4) {
            let name = labels::competition(t, &title.competition);
            let galley = ui.painter().layout_no_wrap(name, theme::bold(12.0), Color32::from_rgb(0x2a, 0x20, 0x05));
            let chip = egui::Rect::from_min_size(egui::pos2(tx - galley.size().x - 34.0, rect.center().y - 13.0), vec2(galley.size().x + 34.0, 26.0));
            ui.painter().rect_filled(chip, 13.0, GOLD);
            widgets::paint_icon(ui.painter(), egui::Rect::from_min_size(chip.min + vec2(8.0, 4.0), vec2(18.0, 18.0)), glyphs::TROPHY, Color32::from_rgb(0x2a, 0x20, 0x05));
            ui.painter().galley(egui::pos2(chip.left() + 28.0, chip.center().y - galley.size().y / 2.0), galley, Color32::BLACK);
            tx = chip.left() - 8.0;
        }
    }
    // the close button, top right
    let close = egui::Rect::from_min_size(egui::pos2(rect.right() - 40.0, rect.top() + 8.0), vec2(30.0, 30.0));
    // a child of its own, so the banner's place in the layout stays as it is
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(close));
    if widgets::close_button(&mut child) {
        *open = false;
    }
}

/// A card of the grid laid on `rect`: the title with its icon, then the contents, which scroll
/// when they need more room than the card has.
fn card(ui: &mut egui::Ui, rect: egui::Rect, title: &str, glyph: &str, content: impl FnOnce(&mut egui::Ui)) {
    ui.painter().rect(rect, 8.0, theme::CARD, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let inner = rect.shrink(PAD);
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("summary-card", title)).max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(inner.expand(2.0).intersect(ui.clip_rect()));
    child.horizontal(|ui| {
        ui.set_height(18.0);
        widgets::icon_glyph(ui, glyph, 15.0, GOLD);
        ui.label(RichText::new(title).font(theme::bold(13.0)).color(GOLD));
    });
    child.add_space(10.0);
    egui::ScrollArea::vertical().id_salt(("summary-card-scroll", title)).auto_shrink([false, false]).show(&mut child, content);
}

fn club_card(ui: &mut egui::Ui, rect: egui::Rect, t: &Translator, files: &GameFiles, world: &World, state: &SummaryState) {
    let Some(c) = &state.club else { return };
    card(ui, rect, &t.text("season-summary-your-club", Some(&args([("club", world.club(c.club).name.clone())]))), glyphs::SHIELD, |ui| {
        let games = c.wins + c.draws + c.losses;
        // the boxes of the record, over the card's whole width
        let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), egui::Sense::hover());
        let boxes = [
            ("season-summary-games", games, theme::TEXT),
            ("season-summary-wins", c.wins, theme::GOOD),
            ("season-summary-draws", c.draws, theme::WARN),
            ("season-summary-losses", c.losses, theme::BAD),
        ];
        for ((key, value, color), r) in boxes.into_iter().zip(modkit::split_columns(row, &[0.0; 4], 6.0)) {
            ui.painter().rect_filled(r, 6.0, theme::PANEL);
            ui.painter().text(egui::pos2(r.center().x, r.top() + 20.0), egui::Align2::CENTER_CENTER, value.to_string(), theme::bold(20.0), color);
            ui.painter().text(egui::pos2(r.center().x, r.bottom() - 11.0), egui::Align2::CENTER_CENTER, t.text(key, None), theme::regular(10.5), theme::MUTED);
        }
        ui.add_space(6.0);
        let percent = if games > 0 { (c.wins * 3 + c.draws) as f64 * 100.0 / (games * 3) as f64 } else { 0.0 };
        line(ui, &t.text("season-summary-goals", None), &t.text("season-summary-goals-value", Some(&args([("for", c.goals_for), ("against", c.goals_against)]))));
        line(ui, &t.text("season-summary-percent", None), &format!("{percent:.0}%"));
        ui.add_space(4.0);
        let player_line = |ui: &mut egui::Ui, key: &str, p: Option<PlayerId>, value: String| {
            if let Some(p) = p {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t.text(key, None)).font(theme::regular(12.0)).color(theme::MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(value).font(theme::bold(12.0)).color(GOLD));
                        ui.label(RichText::new(&world.player(p).name).font(theme::bold(12.0)).color(theme::TEXT));
                        widgets::flag(ui, files, world.player(p).country, 12.0);
                    });
                });
            }
        };
        player_line(ui, "season-summary-top-scorer", c.scorer.map(|s| s.0), c.scorer.map(|s| t.text("season-summary-goals-count", Some(&args([("count", s.1)])))).unwrap_or_default());
        player_line(ui, "season-summary-top-assists", c.assists.map(|s| s.0), c.assists.map(|s| t.text("season-summary-assists-count", Some(&args([("count", s.1)])))).unwrap_or_default());
        player_line(ui, "season-summary-best-rating", c.best.map(|s| s.0), c.best.map(|s| crate::format::rating(t, s.1)).unwrap_or_default());
    });
}

fn line(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).font(theme::regular(12.0)).color(theme::MUTED));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value).font(theme::bold(12.0)).color(theme::TEXT));
        });
    });
}

/// The human coach's place in the coaches' ranking, and the coach of the year.
fn coach_card(ui: &mut egui::Ui, rect: egui::Rect, t: &Translator, files: &GameFiles, world: &World, state: &SummaryState) {
    card(ui, rect, &t.text("awards-ceremony-tab-coach", None), glyphs::COACHES, |ui| {
        let Some(first) = state.coaches.first() else {
            ui.label(RichText::new(t.text("awards-ceremony-coach-unavailable", None)).font(theme::regular(12.0)).color(theme::MUTED));
            return;
        };
        winner_row(ui, files, world, &world.coach(first.coach).name, world.club(first.club).country, &world.club(first.club).name, &labels::season_titles(t, &first.titles), GOLD);
        let me = world.game.human_coaches.first().copied();
        if let Some(i) = me.and_then(|me| state.coaches.iter().position(|c| c.coach == me)) {
            ui.add_space(6.0);
            line(ui, &t.text("season-summary-your-rank", None), &t.text("awards-ceremony-ordinal", Some(&args([("n", (i + 1).to_string())]))));
        }
    });
}

/// A winner: the flag, the name, the club and a note under it.
#[allow(clippy::too_many_arguments)]
fn winner_row(ui: &mut egui::Ui, files: &GameFiles, _world: &World, name: &str, country: i32, club: &str, note: &str, color: Color32) {
    ui.horizontal(|ui| {
        widgets::flag(ui, files, country, 16.0);
        ui.vertical(|ui| {
            ui.label(RichText::new(name).font(theme::bold(14.0)).color(color));
            let under = if note.is_empty() { club.to_owned() } else { format!("{club} · {note}") };
            ui.label(RichText::new(under).font(theme::regular(11.0)).color(theme::MUTED));
        });
    });
}

/// The Ballon d'Or's podium.
fn ballon_card(ui: &mut egui::Ui, rect: egui::Rect, t: &Translator, files: &GameFiles, world: &World, state: &SummaryState) {
    card(ui, rect, &t.text("awards-ceremony-tab-ballon-dor", None), glyphs::STAR, |ui| {
        let top = state.season.ballon_dor(3);
        if top.is_empty() {
            ui.label(RichText::new(t.text("season-summary-nobody", None)).font(theme::regular(12.0)).color(theme::MUTED));
            return;
        }
        let width = ui.available_width();
        // the podium fills the card: the names over the blocks take 66 points
        let (rect, _) = ui.allocate_exact_size(vec2(width, ui.available_height().max(150.0)), egui::Sense::hover());
        let tallest = (rect.height() - 66.0).min(140.0);
        // second, first, third, as on a podium
        let order = [(1usize, 0.17f32, 0.7f32, SILVER), (0, 0.5, 1.0, GOLD), (2, 0.83, 0.52, BRONZE)];
        for (i, fx, share, color) in order {
            let height = tallest * share;
            let Some(c) = top.get(i) else { continue };
            let cx = rect.left() + fx * width;
            let base = rect.bottom();
            let block = egui::Rect::from_min_max(egui::pos2(cx - width * 0.15, base - height), egui::pos2(cx + width * 0.15, base));
            ui.painter().rect_filled(block, egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, color.gamma_multiply(0.35));
            ui.painter().rect_stroke(block, egui::CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Stroke::new(1.0, color), egui::StrokeKind::Inside);
            ui.painter().text(block.center(), egui::Align2::CENTER_CENTER, format!("{}", i + 1), theme::bold(22.0), color);
            let p = world.player(c.player);
            let flag = egui::Rect::from_center_size(egui::pos2(cx, block.top() - 62.0), vec2(20.0, 20.0));
            widgets::paint_jar_image(ui, files, &format!("aflags/{}.png", p.country), flag);
            let name = widgets::fit_text(ui.painter(), &p.name, theme::bold(11.5), width * 0.33);
            ui.painter().text(egui::pos2(cx, block.top() - 40.0), egui::Align2::CENTER_CENTER, name, theme::bold(11.5), Color32::WHITE);
            let club = widgets::fit_text(ui.painter(), &awards::club_name(t, world, c), theme::regular(10.0), width * 0.32);
            ui.painter().text(egui::pos2(cx, block.top() - 25.0), egui::Align2::CENTER_CENTER, club, theme::regular(10.0), theme::MUTED);
            let numbers = t.text("season-summary-podium-numbers", Some(&args([("goals", c.goals), ("games", c.games)])));
            ui.painter().text(egui::pos2(cx, block.top() - 11.0), egui::Align2::CENTER_CENTER, numbers, theme::regular(10.0), theme::MUTED);
        }
    });
}

/// The Golden Shoe, Glove and Boy.
fn prizes_card(ui: &mut egui::Ui, rect: egui::Rect, t: &Translator, files: &GameFiles, world: &World, state: &SummaryState) {
    card(ui, rect, &t.text("season-summary-prizes", None), glyphs::AWARDS, |ui| {
        let season = &state.season;
        let shoe = season.golden_shoe(1);
        let glove = season.golden_glove(world, 1);
        let boy = season.golden_boy(1);
        let entries: [(&str, Option<&&Candidate>, String); 3] = [
            ("awards-ceremony-tab-golden-shoe", shoe.first(), shoe.first().map(|c| t.text("season-summary-goals-count", Some(&args([("count", c.goals)])))).unwrap_or_default()),
            ("awards-ceremony-tab-golden-glove", glove.first(), glove.first().map(|c| crate::format::rating(t, c.rating)).unwrap_or_default()),
            ("awards-ceremony-tab-golden-boy", boy.first(), boy.first().map(|c| t.text("season-summary-age", Some(&args([("age", c.age)])))).unwrap_or_default()),
        ];
        // each prize in two lines: its name and the winner, then his club under the winner
        let label = entries.iter().map(|(key, _, _)| ui.painter().layout_no_wrap(t.text(key, None), theme::regular(11.0), theme::MUTED).size().x).fold(0.0, f32::max) + 10.0;
        for (i, (key, c, note)) in entries.into_iter().enumerate() {
            if i > 0 {
                ui.add_space(8.0);
            }
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(label, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_width(label);
                    ui.label(RichText::new(t.text(key, None)).font(theme::regular(11.0)).color(theme::MUTED));
                });
                match c {
                    Some(c) => {
                        let p = world.player(c.player);
                        winner_row(ui, files, world, &p.name, p.country, &awards::club_name(t, world, c), &note, theme::TEXT);
                    }
                    None => {
                        ui.label(RichText::new(t.text("season-summary-nobody", None)).font(theme::regular(12.0)).color(theme::MUTED));
                    }
                }
            });
        }
    });
}

/// The team of the year as a list by line (the ceremony draws it on a pitch, too small here).
fn team_card(ui: &mut egui::Ui, rect: egui::Rect, t: &Translator, files: &GameFiles, state: &SummaryState) {
    card(ui, rect, &t.text("awards-ceremony-tab-team-of-year", None), glyphs::USERS, |ui| {
        if state.team.is_empty() {
            ui.label(RichText::new(t.text("season-summary-nobody", None)).font(theme::regular(12.0)).color(theme::MUTED));
            return;
        }
        // the eleven rows share the card's height, up to 20 points each
        let width = ui.available_width();
        let row = (ui.available_height() / state.team.len() as f32).clamp(16.0, 20.0);
        let (rect, _) = ui.allocate_exact_size(vec2(width, row * state.team.len() as f32), egui::Sense::hover());
        let slot = state.team.iter().map(|e| ui.painter().layout_no_wrap(labels::team_slot(t, e.slot), theme::regular(10.0), theme::MUTED).size().x).fold(0.0, f32::max);
        for (i, e) in state.team.iter().enumerate() {
            let y = rect.top() + row * (i as f32 + 0.5);
            let painter = ui.painter_at(rect);
            painter.text(egui::pos2(rect.left() + slot, y), egui::Align2::RIGHT_CENTER, labels::team_slot(t, e.slot), theme::regular(10.0), theme::MUTED);
            let flag = egui::Rect::from_center_size(egui::pos2(rect.left() + slot + 16.0, y), vec2(14.0, 14.0));
            widgets::paint_jar_image(ui, files, &format!("aflags/{}.png", e.country), flag);
            let name = painter.text(egui::pos2(flag.right() + 6.0, y), egui::Align2::LEFT_CENTER, &e.name, theme::bold(12.0), theme::TEXT);
            let room = rect.right() - name.right() - 6.0;
            let club = widgets::fit_text(&painter, &e.club, theme::regular(10.0), room);
            painter.text(egui::pos2(name.right() + 6.0, y), egui::Align2::LEFT_CENTER, club, theme::regular(10.0), theme::MUTED);
        }
    });
}

fn champions_card(ui: &mut egui::Ui, rect: egui::Rect, t: &Translator, files: &GameFiles, world: &World, state: &SummaryState) {
    card(ui, rect, &t.text("season-summary-champions", None), glyphs::TROPHY, |ui| {
        if state.champions.is_empty() {
            ui.label(RichText::new(t.text("season-summary-nobody", None)).font(theme::regular(12.0)).color(theme::MUTED));
            return;
        }
        let human = state.club.as_ref().map(|c| c.club);
        {
            ui.spacing_mut().item_spacing.y = 4.0;
            for c in &state.champions {
                let Some(champion) = c.champion else { continue };
                let mine = human == Some(champion);
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), egui::Sense::hover());
                let fill = if mine { GOLD_DARK.gamma_multiply(0.45) } else if response.hovered() { theme::HOVER } else { theme::PANEL };
                ui.painter().rect_filled(rect, 6.0, fill);
                widgets::paint_club_badge(ui, files, world, champion, egui::Rect::from_min_size(rect.min + vec2(6.0, 5.0), vec2(24.0, 24.0)));
                let width = rect.width() - 46.0;
                let competition = widgets::fit_text(ui.painter(), &widgets::competition_name(t, world, c.competition), theme::regular(10.0), width);
                ui.painter().text(egui::pos2(rect.left() + 38.0, rect.top() + 10.0), egui::Align2::LEFT_CENTER, competition, theme::regular(10.0), theme::MUTED);
                let mut name = world.club(champion).name.clone();
                if let Some(r) = c.runner_up {
                    name = t.text("season-summary-final", Some(&args([("champion", name), ("runner_up", world.club(r).name.clone())])));
                }
                let name = widgets::fit_text(ui.painter(), &name, theme::bold(12.0), width);
                ui.painter().text(egui::pos2(rect.left() + 38.0, rect.top() + 24.0), egui::Align2::LEFT_CENTER, name, theme::bold(12.0), if mine { GOLD } else { theme::TEXT });
            }
        }
    });
}
