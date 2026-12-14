//! Not in the original: the call-up of the national team the human coaches. The game calls up
//! the best players every year (`ag.jP()`, which in the original leaves a human team alone, for
//! a screen that is not ported); here he drops players and calls up others of the country until
//! the next call-up.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{ClubId, PlayerId};
use brasfoot_model::player::StarLevel;
use brasfoot_model::world::World;
use brasfoot_simulation::national_teams::{self, SQUAD_MAX, SQUAD_MIN};
use eframe::egui::{self, Stroke, pos2, vec2};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{controls, modkit, new_game, widgets};
use crate::{glyphs, motion, theme};

const ROW: f32 = 30.0;
/// The room of the button at the end of a row.
const BUTTON: f32 = 40.0;

pub struct NationalCallState {
    pub team: ClubId,
    /// 0 every position, else the position plus one.
    filter: usize,
    search: String,
    /// The country's players out of the squad with their strength, the best first; made again
    /// after each change.
    pool: Option<Vec<(PlayerId, i32)>>,
}

impl NationalCallState {
    pub fn new(team: ClubId) -> Self {
        NationalCallState { team, filter: 0, search: String::new(), pool: None }
    }
}

/// Lower case without accents, for the search by name.
pub fn folded(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// The x of the columns in a row of `width`: where the name ends, where the club starts and
/// ends, the centers of the age and of the strength.
fn columns(width: f32) -> [f32; 5] {
    let inner = width - BUTTON;
    [inner * 0.46, inner * 0.48, inner * 0.76, inner * 0.84, inner * 0.95]
}

pub fn header(ui: &mut egui::Ui, t: &Translator) {
    header_over(ui, t, 0.0);
}

/// [`header`] over rows `lane` narrower (the scroll bar's).
pub fn header_over(ui: &mut egui::Ui, t: &Translator, lane: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, 24.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 6.0, theme::HEADER);
    let c = columns(width - lane);
    let y = rect.center().y;
    let font = theme::bold(11.0);
    painter.text(pos2(rect.left() + 8.0, y), egui::Align2::LEFT_CENTER, t.text("national-call-header-player", None), font.clone(), theme::MUTED);
    painter.text(pos2(rect.left() + c[1], y), egui::Align2::LEFT_CENTER, t.text("national-call-header-club", None), font.clone(), theme::MUTED);
    painter.text(pos2(rect.left() + c[3], y), egui::Align2::CENTER_CENTER, t.text("national-call-header-age", None), font.clone(), theme::MUTED);
    painter.text(pos2(rect.left() + c[4], y), egui::Align2::CENTER_CENTER, t.text("national-call-header-strength", None), font, theme::MUTED);
}

/// What a row of the squad shows besides the player: injured (with the text under the mouse)
/// and called up over the limit for one of them.
#[derive(Default)]
pub struct RowNotes {
    pub injured: Option<String>,
    pub cover: Option<String>,
}

/// The squad's notes for a player of the human's national team.
pub fn notes_for(t: &Translator, s: &CareerScreen, team: ClubId, p: PlayerId) -> RowNotes {
    let world = &s.career.world;
    let x = world.player(p);
    let injured = x.is_injured(world.today_millis()).then(|| t.text("national-call-injured", Some(&args([("date", crate::format::date_medium(t, &s.career.runtime.clock, x.injured_until))]))));
    let cover = national_teams::cover_of(world, team, p).map(|c| t.text("national-call-cover-tip", Some(&args([("name", world.player(c.injured).name.clone())]))));
    RowNotes { injured, cover }
}

/// A player's row with the button at its end; true when the button was clicked.
#[allow(clippy::too_many_arguments)]
pub fn row(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, p: PlayerId, strength: i32, index: usize, glyph: &str, color: egui::Color32, enabled: bool, tip: &str, notes: &RowNotes) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, ROW), egui::Sense::hover());
    if index % 2 == 1 {
        ui.painter().rect_filled(rect, 4.0, theme::ROW_ALT);
    }
    let x = world.player(p);
    let c = columns(width);
    let y = rect.center().y;
    widgets::paint_position_badge(ui.painter(), t, pos2(rect.left() + 16.0, y), x.position);
    let mut left = rect.left() + 32.0;
    if notes.injured.is_some()
        && let Some(uri) = files.jar_image(ui.ctx(), "aicons/icontusao.png")
    {
        egui::Image::new(uri).paint_at(ui, egui::Rect::from_center_size(pos2(left + 7.0, y), vec2(14.0, 14.0)));
        left += 18.0;
    }
    if x.star_level() != StarLevel::None {
        widgets::paint_star(ui, files, egui::Rect::from_center_size(pos2(left + 7.0, y), vec2(14.0, 14.0)), x.star_level());
        left += 18.0;
    }
    let cups = widgets::world_cups(world, p);
    if cups > 0 {
        widgets::paint_world_cup(ui.painter(), egui::Rect::from_center_size(pos2(left + 7.0, y), vec2(14.0, 14.0)), cups);
        left += 17.0;
    }
    let painter = ui.painter();
    let mut room = rect.left() + c[0] - left;
    if notes.cover.is_some() {
        // the tag of a player called up over the limit, at the end of the name's room
        let tag = painter.layout_no_wrap(t.text("national-call-cover-tag", None), theme::bold(9.0), theme::STAR);
        let tag_rect = egui::Rect::from_min_size(pos2(rect.left() + c[0] - tag.size().x - 6.0, y - tag.size().y / 2.0 - 2.0), tag.size() + vec2(6.0, 4.0));
        painter.rect_stroke(tag_rect, 4.0, Stroke::new(1.0, theme::STAR), egui::StrokeKind::Inside);
        painter.galley(tag_rect.min + vec2(3.0, 2.0), tag, theme::STAR);
        room -= tag_rect.width() + 6.0;
    }
    let name = widgets::fit_text(painter, &x.name, theme::bold(12.0), room);
    painter.text(pos2(left, y), egui::Align2::LEFT_CENTER, name, theme::bold(12.0), if notes.injured.is_some() { theme::MUTED } else { theme::TEXT });
    let club = x.club.map(|k| widgets::club_name(t, world, k)).unwrap_or_else(|| t.text("national-call-no-club", None));
    let club = widgets::fit_text(painter, &club, theme::regular(11.0), c[2] - c[1]);
    painter.text(pos2(rect.left() + c[1], y), egui::Align2::LEFT_CENTER, club, theme::regular(11.0), theme::MUTED);
    painter.text(pos2(rect.left() + c[3], y), egui::Align2::CENTER_CENTER, x.age.to_string(), theme::regular(12.0), theme::TEXT);
    painter.text(pos2(rect.left() + c[4], y), egui::Align2::CENTER_CENTER, strength.to_string(), theme::bold(12.0), theme::TEXT);
    let place = egui::Rect::from_center_size(pos2(rect.right() - BUTTON / 2.0, y), vec2(28.0, 28.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
    let clicked = widgets::icon_button(&mut child, glyph, 18.0, color, enabled).on_hover_text(tip).clicked();
    let lines: Vec<&String> = [&notes.injured, &notes.cover].into_iter().flatten().collect();
    if !lines.is_empty() && response.hovered() && !place.contains(response.hover_pos().unwrap_or_default()) {
        response.on_hover_text(lines.iter().map(|l| l.as_str()).collect::<Vec<_>>().join("\n"));
    }
    clicked
}

pub fn window(s: &mut CareerScreen, state: &mut NationalCallState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let (mut call, mut drop) = (None, None);
    motion::dialog(ctx, "national-call", open, vec2(1000.0, 680.0), frame, |ui, open| {
        let world = &s.career.world;
        let team = state.team;
        let name = new_game::country_name(t, world.club(team).country);
        if widgets::dialog_title(ui, files, Some(glyphs::USERS), &t.text("national-call-title", Some(&args([("team", name.clone())])))) {
            *open = false;
        }
        ui.label(egui::RichText::new(t.text("national-call-intro", None)).font(theme::regular(13.0)).color(theme::MUTED));
        // not in the original: while the team plays a tournament the squad stays as confirmed
        let locked = brasfoot_simulation::national_job::squad_locked(world, team).map(|c| crate::screens::national_confirm::locked_text(t, world, c));
        if let Some(text) = &locked {
            ui.add_space(4.0);
            ui.label(egui::RichText::new(text).font(theme::bold(13.0)).color(theme::STAR));
        }
        ui.add_space(10.0);
        let squad = world.club(team).squad.clone();
        // the squad by position, the strongest first
        let mut listed: Vec<(PlayerId, i32)> = squad.iter().map(|&p| (p, brasfoot_engine::tactics::best_value(world, p))).collect();
        listed.sort_by(|a, b| world.player(a.0).position.cmp(&world.player(b.0).position).then(b.1.cmp(&a.1)));
        let pool = state.pool.get_or_insert_with(|| {
            let country = world.game.countries.iter().copied().find(|&c| world.country(c).national_team == Some(team));
            let mut list: Vec<(PlayerId, i32)> = country
                .map(|c| national_teams::eligible_players(world, c))
                .unwrap_or_default()
                .into_iter()
                .filter(|p| !squad.contains(p))
                .map(|p| (p, brasfoot_engine::tactics::best_value(world, p)))
                .collect();
            list.sort_by(|a, b| b.1.cmp(&a.1));
            list
        });
        let (full, short) = (!national_teams::has_place(world, team), squad.len() <= SQUAD_MIN);
        // with the squad full, a call-up covers one of the injured until he is back
        let covering = (squad.len() >= SQUAD_MAX).then(|| national_teams::uncovered_injured(world, team).first().copied()).flatten();
        let notes: Vec<RowNotes> = listed.iter().map(|&(p, _)| notes_for(t, s, team, p)).collect();
        let height = ui.available_height() - 52.0;
        ui.horizontal_top(|ui| {
            // the squad, each with the button that drops him
            ui.vertical(|ui| {
                ui.set_width(440.0);
                ui.set_height(height);
                ui.horizontal(|ui| {
                    ui.set_height(30.0);
                    let a = args([("count", squad.len()), ("max", SQUAD_MAX)]);
                    ui.label(egui::RichText::new(t.text("national-call-squad", Some(&a))).font(theme::bold(14.0)));
                });
                // not in the original: the injured and the places they open over the limit
                let injured = squad.iter().filter(|&&p| world.player(p).is_injured(world.today_millis())).count();
                let extra = national_teams::covers(world, team);
                if injured > 0 {
                    let free = national_teams::uncovered_injured(world, team).len();
                    let a = args([("injured", injured), ("covers", extra), ("free", free)]);
                    ui.label(egui::RichText::new(t.text("national-call-injured-line", Some(&a))).font(theme::regular(12.0)).color(theme::STAR));
                    ui.add_space(26.0);
                } else {
                    ui.add_space(46.0);
                }
                // the squad in a block of its own
                modkit::framed(ui, None, |ui| {
                    header_over(ui, t, modkit::lane(ui, listed.len(), ROW, ui.available_height() - 26.0));
                    ui.add_space(2.0);
                    let tip = if let Some(text) = &locked {
                        text.clone()
                    } else if short {
                        t.text("national-call-short", Some(&args([("min", SQUAD_MIN)])))
                    } else {
                        t.text("national-call-drop", None)
                    };
                    egui::ScrollArea::vertical().id_salt("national-call-squad").auto_shrink([false, false]).show(ui, |ui| {
                        for (i, &(p, strength)) in listed.iter().enumerate() {
                            if row(ui, t, files, world, p, strength, i, glyphs::DROP_PLAYER, theme::TEXT_RED, !short && locked.is_none(), &tip, &notes[i]) {
                                drop = Some(p);
                            }
                        }
                    });
                });
            });
            ui.add_space(14.0);
            let (line, _) = ui.allocate_exact_size(vec2(1.0, height), egui::Sense::hover());
            ui.painter().rect_filled(line, 0.0, theme::BORDER);
            ui.add_space(14.0);
            // the country's other players, each with the button that calls him up
            ui.vertical(|ui| {
                ui.set_height(height);
                ui.horizontal(|ui| {
                    ui.set_height(30.0);
                    ui.label(egui::RichText::new(t.text("national-call-pool", None)).font(theme::bold(14.0)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let hint = egui::RichText::new(t.text("national-call-search", None)).color(theme::MUTED);
                        ui.add(egui::TextEdit::singleline(&mut state.search).hint_text(hint).desired_width(220.0).margin(vec2(8.0, 6.0)));
                        widgets::icon_glyph(ui, glyphs::SEARCH, 16.0, theme::MUTED);
                    });
                });
                ui.add_space(6.0);
                let mut choices = vec![t.text("national-call-all", None)];
                choices.extend((0..5).map(|i| t.text(&format!("national-call-pos-{i}"), None)));
                if let Some(i) = controls::segmented(ui, &choices, state.filter) {
                    state.filter = i;
                }
                ui.add_space(8.0);
                // the pool in a block of its own
                modkit::framed(ui, None, |ui| {
                    let search = folded(state.search.trim());
                    let shown: Vec<(PlayerId, i32)> = pool
                        .iter()
                        .copied()
                        .filter(|&(p, _)| state.filter == 0 || world.player(p).position == state.filter as i32 - 1)
                        .filter(|&(p, _)| search.is_empty() || folded(&world.player(p).name).contains(&search))
                        .collect();
                    header_over(ui, t, modkit::lane(ui, shown.len(), ROW, ui.available_height() - 26.0));
                    ui.add_space(2.0);
                    if shown.is_empty() {
                        ui.add_space(20.0);
                        ui.label(egui::RichText::new(t.text("national-call-empty", None)).font(theme::regular(13.0)).color(theme::MUTED));
                        return;
                    }
                    let tip = if let Some(text) = &locked {
                        text.clone()
                    } else if full {
                        t.text("national-call-full", Some(&args([("max", SQUAD_MAX)])))
                    } else if let Some(injured) = covering {
                        t.text("national-call-call-cover", Some(&args([("name", world.player(injured).name.clone())])))
                    } else {
                        t.text("national-call-call", None)
                    };
                    let today = world.today_millis();
                    egui::ScrollArea::vertical().id_salt("national-call-pool").auto_shrink([false, false]).show_rows(ui, ROW, shown.len(), |ui, range| {
                        for i in range {
                            let (p, strength) = shown[i];
                            let x = world.player(p);
                            let notes = RowNotes { injured: x.is_injured(today).then(|| t.text("national-call-injured", Some(&args([("date", crate::format::date_medium(t, &s.career.runtime.clock, x.injured_until))])))), cover: None };
                            if row(ui, t, files, world, p, strength, i, glyphs::CALL_UP, theme::GOOD, !full && locked.is_none(), &tip, &notes) {
                                call = Some(p);
                            }
                        }
                    });
                });
            });
        });
        ui.add_space(10.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("national-call-close", None), controls::Kind::Secondary, true).clicked() {
                *open = false;
            }
        });
    });
    if let Some(p) = call
        && s.career.national_call_up(p)
    {
        state.pool = None;
    }
    if let Some(p) = drop
        && s.career.national_drop(p)
    {
        state.pool = None;
    }
}
