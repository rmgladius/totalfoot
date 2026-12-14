//! The club's matches (`a.L`, "Jogos do seu time"): date, competition, venue, opponent, score.

use brasfoot_i18n::Translator;
use eframe::egui::{self, Color32};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::widgets::{self, crest};
use crate::screens::modkit;
use crate::{format, glyphs, motion, theme, view};

pub fn window(s: &mut CareerScreen, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = crate::screens::modkit::window_frame();
    motion::dialog(ctx, "calendar", open, egui::vec2(736.0, 576.0), frame, |ui, open| {
            // a.eg's Agenda menu: "Jogos Amistosos" (eg.re()), for the human's own club
            // not in the original: also for the national team he coaches, from its menu
            let national = s.career.human_national_team().map(|(_, team)| team);
            let can_mark = (s.career.human_club() == Some(s.club) || national == Some(s.club)) && !s.career.world.game.season_over && s.career.world.mods.pre_season.is_none();
            let mut friendlies = false;
            if widgets::dialog_title_with(ui, files, Some(glyphs::CALENDAR), &t.text("calendar-title", None), |ui| {
                if can_mark && crate::screens::controls::compact_button(ui, &t.text("calendar-friendlies", None), crate::screens::controls::Kind::Secondary, true).clicked() {
                    friendlies = true;
                }
            }) {
                *open = false;
            }
            if friendlies {
                *open = false;
                s.open_friendlies();
                return;
            }
            ui.add_space(2.0);
            let world = &s.career.world;
            let columns: Vec<(String, f32)> = vec![
                (t.text("calendar-column-date", None), 150.0),
                (t.text("calendar-column-competition", None), 230.0),
                (t.text("calendar-column-venue", None), 60.0),
                (t.text("calendar-column-opponent", None), 230.0),
                (t.text("calendar-column-score", None), 60.0),
            ];
            let kickoffs = crate::kickoff::Kickoffs::new(world);
            let clock = &s.career.runtime.clock;
            // each match's line and what it sorts by
            struct Line {
                when: String,
                competition: String,
                home: bool,
                opponent: Option<brasfoot_model::ids::ClubId>,
                score: Option<(String, Color32)>,
            }
            let lines: Vec<Line> = view::club_matches(world, s.club)
                .into_iter()
                .map(|m| {
                    let g = world.game_match(m);
                    let home = g.home == Some(s.club);
                    let date = world.game.days.get(g.day as usize).map(|d| d.date).unwrap_or(0);
                    // not in the game: the date with its weekday and kick-off time
                    let when = match kickoffs.of(world, clock, m) {
                        Some(k) => format::kickoff_with_date(t, clock, date, k),
                        None => format::date(t, clock, date),
                    };
                    let score = g.played.then(|| {
                        let (mine, theirs) = if home { (g.home_goals, g.away_goals) } else { (g.away_goals, g.home_goals) };
                        let color = if mine > theirs {
                            theme::TEXT_GREEN
                        } else if mine < theirs {
                            theme::TEXT_RED
                        } else {
                            theme::TEXT
                        };
                        (widgets::score(world, m), color)
                    });
                    Line { when, competition: g.competition.map(|c| widgets::competition_name(t, world, c)).unwrap_or_default(), home, opponent: if home { g.away } else { g.home }, score }
                })
                .collect();
            let keys: Vec<Vec<modkit::SortKey>> = lines
                .iter()
                .enumerate()
                .map(|(i, l)| {
                    vec![
                        modkit::SortKey::Number(i as f64),
                        modkit::SortKey::Text(l.competition.clone()),
                        modkit::SortKey::Number(if l.home { 0.0 } else { 1.0 }),
                        l.opponent.map_or(modkit::SortKey::Missing, |r| modkit::SortKey::Text(widgets::club_name(t, world, r))),
                        l.score.as_ref().map_or(modkit::SortKey::Missing, |(text, _)| modkit::sort_key(text)),
                    ]
                })
                .collect();
            // the table in a block of its own
            modkit::framed(ui, None, |ui| {
                let lane = modkit::lane(ui, lines.len(), 26.0, ui.available_height() - 28.0);
                let widths = modkit::spread(&columns, ui.available_width() - lane);
                let order = modkit::sort_header(ui, "calendar", &columns, &widths, &keys);
                ui.add_space(2.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                let width: f32 = widths.iter().sum();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 26.0, order.len(), |ui, range| {
                    for k in range {
                        let l = &lines[order[k]];
                        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 26.0), egui::Sense::hover());
                        let hover = motion::toward(ui.ctx(), response.id, response.hovered(), motion::HOVER);
                        let base = if k % 2 == 0 { theme::PANEL } else { theme::ROW_ALT };
                        ui.painter().rect_filled(rect, 4.0, motion::mix(base, theme::HOVER, hover));
                        let y = rect.center().y;
                        let mut x = rect.left() + 6.0;
                        let font = theme::regular(12.5);
                        ui.painter().text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, &l.when, font.clone(), theme::TEXT);
                        x += widths[0];
                        let name = widgets::fit_text(ui.painter(), &l.competition, font.clone(), widths[1] - 10.0);
                        ui.painter().text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, name, font.clone(), theme::TEXT);
                        x += widths[1];
                        ui.painter().text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, t.text(if l.home { "calendar-home" } else { "calendar-away" }, None), font.clone(), theme::MUTED);
                        x += widths[2];
                        if let Some(r) = l.opponent {
                            widgets::paint_club_badge(ui, files, world, r, egui::Rect::from_min_size(egui::pos2(x, rect.top() + 3.0), egui::vec2(20.0, 20.0)));
                            let name = widgets::fit_text(ui.painter(), &widgets::club_name(t, world, r), theme::bold(12.5), widths[3] - 34.0);
                            ui.painter().text(egui::pos2(x + 26.0, y), egui::Align2::LEFT_CENTER, name, theme::bold(12.5), theme::TEXT);
                        }
                        x += widths[3];
                        if let Some((text, color)) = &l.score {
                            ui.painter().text(egui::pos2(x, y), egui::Align2::LEFT_CENTER, text, theme::bold(12.5), *color);
                        }
                    }
                });
            });
            let _ = crest;
        });
}
