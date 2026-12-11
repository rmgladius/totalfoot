//! The message center (`a.bn`, "Central de Mensagens"): the coach's messages, newest first
//! (`b.u`, the mod's `b.ar` renderer), the one picked on the right with the board's question
//! when it may fine the player.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{CoachId, MatchId};
use brasfoot_simulation::friendlies::NATIONAL_FRIENDLY_SENDER;
use brasfoot_simulation::national_job;
use brasfoot_model::saved::Message;
use brasfoot_model::world::World;
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::glyphs;
use crate::screens::career::CareerScreen;
use crate::screens::{menu, widgets};
use crate::{format, motion, theme};
use crate::screens::controls;

/// `components.as.vm()` of the mod's newspaper messages (`b.ar`, `bfmod.Jornal`).
const NEWSPAPER: i32 = 77;

#[derive(Default)]
pub struct MessagesState {
    /// The index in the coach's list of the message shown (`bn.zX`).
    selected: Option<usize>,
    /// "Multado!" after a fine, for the message it was given on.
    fined: Option<usize>,
    /// The inbox shown: the national team's or the club's.
    national: Option<bool>,
}

/// Not in the original, where the coach has one list: whether a message is about his national
/// team (the federation's notes, its friendlies, its competitions and matches) rather than his
/// club. The club's menu shows the others, the national team's menu these.
pub fn is_national(world: &World, coach: CoachId, m: &Message) -> bool {
    if m.sender == national_job::NATIONAL_SENDER || m.sender == NATIONAL_FRIENDLY_SENDER {
        return true;
    }
    if m.sender == national_job::WORLD_CUP_SENDER {
        return false;
    }
    if let Some(c) = m.competition
        && matches!(world.competition(c).kind, 7 | 9 | 13 | 14)
    {
        return true;
    }
    let team = world.coach(coach).national_team;
    m.game.is_some_and(|g| {
        let g = world.game_match(g);
        team.is_some() && (g.home == team || g.away == team)
    })
}

/// The indexes of the coach's messages of one inbox (the national team's or the club's), oldest
/// first.
pub fn inbox(world: &World, coach: CoachId, national: bool) -> Vec<usize> {
    let list = &world.coach(coach).messages;
    (0..list.len()).filter(|&i| is_national(world, coach, &list[i]) == national).collect()
}

/// `best.ar.tP[vm()] + " " + vp()`: the subject column. Not in the original: a title's or a
/// prize's subject names the competition ("Premiação recebida: Copa do Brasil").
/// Not in the original: an injury in a week of heavy training.
fn training_note(t: &Translator, m: &Message) -> Option<(String, String)> {
    if m.sender != brasfoot_simulation::training::TRAINING_SENDER {
        return None;
    }
    let a = args([("name", m.text1.clone()), ("days", m.value_sc.to_string())]);
    Some((t.text("training-injury-subject", Some(&a)), t.text("training-injury-body", Some(&a))))
}

fn subject(t: &Translator, world: &World, m: &Message) -> String {
    if let Some((subject, _)) = training_note(t, m) {
        return subject;
    }
    if let Some((subject, _)) = national_note(t, world, m) {
        return subject;
    }
    let base = t.text(&format!("message-subject-{}", m.sender), None);
    if let Some(game) = friendly_game(world, m) {
        return t.text("message-subject-detail", Some(&args([("subject", base), ("text", friendly_teams(t, world, game))])));
    }
    if let Some(c) = detailed(m).then(|| competition_of(world, m)).flatten() {
        return t.text("message-subject-detail", Some(&args([("subject", base), ("text", widgets::competition_name(t, world, c))])));
    }
    let text1 = text1(t, world, m);
    if m.sender == NEWSPAPER {
        return t.text("message-center-newspaper", Some(&args([("text", text1)])));
    }
    if text1.is_empty() { base } else { t.text("message-center-subject", Some(&args([("subject", base), ("text", text1)]))) }
}

/// Not in the original: the messages of titles and prizes, which the screen writes with the
/// competition, the round won and the place.
fn detailed(m: &Message) -> bool {
    matches!((m.sender, m.message_id), (24, 77) | (25, 76) | (25, 78) | (26, 79) | (26, 80))
}

/// Not in the original: how far a national team went in a cup, as a sentence.
fn reached_text(t: &Translator, reached: i32) -> String {
    match reached {
        1 | 2 | 4 | 8 | 16 => t.text(&format!("national-reached-{reached}"), None),
        r if r >= national_job::GROUPS => t.text("national-reached-groups", None),
        _ => t.text("national-reached-knockout", None),
    }
}

/// Not in the original: the federation's notes to the coach of its national team and the
/// World Cup's to the clubs' coaches: the subject and the text.
fn national_note(t: &Translator, world: &World, m: &Message) -> Option<(String, String)> {
    use national_job::note;
    if m.sender == national_job::WORLD_CUP_SENDER {
        let amount = m.money.map(|x| format::money(t, x).trim().to_owned()).unwrap_or_default();
        let (players, champions) = (m.round.unwrap_or(0), m.place.unwrap_or(0));
        let key = if champions > 0 { "national-note-41-champions" } else { "national-note-41" };
        let a = args([("amount", amount), ("players", players.to_string()), ("champions", champions.to_string())]);
        return Some((t.text("national-subject-41", None), t.text(key, Some(&a))));
    }
    if m.sender != national_job::NATIONAL_SENDER {
        return None;
    }
    let base = t.text("message-subject-37", None);
    let competition = m.competition.filter(|c| c.index() < world.competitions.len()).map(|c| widgets::competition_name(t, world, c));
    let detail = |text: String| t.text("message-subject-detail", Some(&args([("subject", base.clone()), ("text", text)])));
    match m.message_id {
        note::WIN..=note::LOSS_STRONGER => {
            let game = m.game.filter(|g| g.index() < world.matches.len())?;
            let g = world.game_match(game);
            let name = |c: Option<brasfoot_model::ids::ClubId>| c.map(|c| widgets::club_name(t, world, c)).unwrap_or_default();
            let score = t.text("national-score", Some(&args([("home", name(g.home)), ("home_goals", g.home_goals.to_string()), ("away_goals", g.away_goals.to_string()), ("away", name(g.away))])));
            let label = competition.unwrap_or_else(|| t.text("national-friendly", None));
            let line = t.text("national-line", Some(&args([("score", score.clone()), ("competition", label)])));
            let key = format!("national-note-{}-{}", m.message_id, m.value_sc.clamp(0, 1));
            Some((detail(score), t.text(&key, Some(&args([("line", line)])))))
        }
        note::CHAMPION..=note::QUALIFIED_UNEXPECTED => {
            let competition = competition?;
            let (reached, target) = (m.round.unwrap_or(0), m.place.unwrap_or(0));
            let place_target = crate::screens::national_confirm::target_text(t, target, true);
            let cup_target = crate::screens::national_confirm::target_text(t, target, false);
            let a = args([
                ("competition", competition.clone()),
                ("reached", reached_text(t, reached)),
                ("target", if matches!(m.message_id, note::PLACE_MET | note::PLACE_MISSED) { place_target } else { cup_target }),
                ("place", reached.to_string()),
            ]);
            let key = match m.message_id {
                note::NO_TARGET if reached < national_job::GROUPS => "national-note-24-knockout".to_owned(),
                note::PLACE_MET..=note::QUALIFIED_UNEXPECTED if reached == 0 => format!("national-note-{}-playoff", m.message_id),
                id => format!("national-note-{id}"),
            };
            Some((detail(competition), t.text(&key, Some(&a))))
        }
        id @ (note::WARNING | note::SACKED | note::WORLD_CHAMPIONS) => {
            let a = args([("count", m.round.unwrap_or(0).to_string())]);
            Some((detail(t.text(&format!("national-subject-{id}"), None)), t.text(&format!("national-note-{id}"), Some(&a))))
        }
        _ => None,
    }
}

/// Not in the original: the friendly of the national team a message tells of.
fn friendly_game(world: &World, m: &Message) -> Option<MatchId> {
    m.game.filter(|g| m.sender == NATIONAL_FRIENDLY_SENDER && g.index() < world.matches.len())
}

/// "Brasil x Alemanha"
fn friendly_teams(t: &Translator, world: &World, game: MatchId) -> String {
    let g = world.game_match(game);
    let name = |c: Option<brasfoot_model::ids::ClubId>| c.map(|c| widgets::club_name(t, world, c)).unwrap_or_default();
    t.text("message-friendly-teams", Some(&args([("home", name(g.home)), ("away", name(g.away))])))
}

/// The text of a friendly the federation set: the teams, the day and where to set others.
fn friendly_body(t: &Translator, world: &World, clock: &brasfoot_model::clock::Clock, game: MatchId) -> String {
    let g = world.game_match(game);
    let date = world.game.days.get(g.day.max(0) as usize).map(|d| format::date(t, clock, d.date)).unwrap_or_default();
    t.text("message-friendly-body", Some(&args([("teams", friendly_teams(t, world, game)), ("date", date)])))
}

/// The competition of a title or a prize: kept in the message, or the one of the stage.
fn competition_of(world: &World, m: &Message) -> Option<brasfoot_model::ids::CompetitionId> {
    m.competition
        .or_else(|| m.stage.filter(|s| s.index() < world.stages.len()).and_then(|s| world.stage(s).competition))
        .filter(|c| c.index() < world.competitions.len())
}

/// Not in the original: the text of a title or a prize with what it was for; none when the
/// message does not keep its competition (the original's text then).
fn detailed_body(t: &Translator, world: &World, m: &Message) -> Option<String> {
    let competition = widgets::competition_name(t, world, competition_of(world, m)?);
    // the amount written out ends with a space when it has no thousands ("15 milhões ")
    let amount = m.money.map(|money| format::money(t, money).trim().to_owned()).unwrap_or_default();
    let text = match (m.sender, m.message_id) {
        (24, 77) | (25, 76) | (25, 78) => t.text(&format!("message-title-{}", m.message_id), Some(&args([("competition", competition)]))),
        (26, 79) => match m.round.zip(m.stage).filter(|(r, s)| *r >= 0 && (*r as usize) < world.stage(*s).rounds.len()) {
            Some((round, stage)) => {
                let round = t.text(&format!("round-in-{}", widgets::knockout_round_key(world, stage, round)), None);
                t.text("message-prize-round", Some(&args([("amount", amount), ("round", round), ("competition", competition)])))
            }
            None => t.text("message-prize-round-unknown", Some(&args([("amount", amount), ("competition", competition)]))),
        },
        (26, 80) => match m.place {
            Some(place) => t.text("message-prize-place", Some(&args([("amount", amount), ("place", place.to_string()), ("competition", competition)]))),
            None => t.text("message-prize-place-unknown", Some(&args([("amount", amount), ("competition", competition)]))),
        },
        _ => return None,
    };
    Some(text)
}

/// `vp()`, composed by the screens for the messages the port keeps as data (the stage or the
/// competition of a prize).
fn text1(t: &Translator, world: &World, m: &Message) -> String {
    if let Some(stage) = m.stage {
        widgets::stage_name(t, world, stage)
    } else if let Some(c) = m.competition {
        widgets::competition_name(t, world, c)
    } else {
        m.text1.clone()
    }
}

/// `vq()`, with the prize the port keeps as a number and the continental cup it keeps as a
/// confederation.
fn text2(t: &Translator, m: &Message) -> String {
    match (m.money, m.confederation) {
        (Some(money), _) => format::money(t, money),
        (None, Some(confederation)) => t.text(&format!("message-continental-title-{confederation}"), None),
        (None, None) => m.text2.clone(),
    }
}

/// `bn.a(as)`: the text, `$1` and `$2` filled in for the kinds that have them, else followed by
/// `vq()`.
fn body(t: &Translator, world: &World, clock: &brasfoot_model::clock::Clock, m: &Message) -> String {
    if let Some((_, text)) = training_note(t, m) {
        return text;
    }
    if let Some((_, text)) = national_note(t, world, m) {
        return text;
    }
    if let Some(game) = friendly_game(world, m) {
        return friendly_body(t, world, clock, game);
    }
    if let Some(text) = detailed(m).then(|| detailed_body(t, world, m)).flatten() {
        return text;
    }
    let (p1, p2) = (text2(t, m), text1(t, world, m));
    let key = format!("message-body-{}", m.message_id);
    match m.sender {
        24 | 28 | 29 | 34 => t.text(&key, Some(&args([("p1", p1), ("p2", String::new())]))),
        26 => t.text(&key, Some(&args([("p1", p1), ("p2", p2)]))),
        _ => {
            let text = if m.sender == NEWSPAPER { String::new() } else { t.text(&key, Some(&args([("p1", String::new()), ("p2", String::new())]))) };
            if p1.is_empty() { text } else { format!("{text} {p1}") }
        }
    }
}

fn date(s: &CareerScreen, t: &Translator, m: &Message) -> String {
    match m.day {
        Some(day) => format::date(t, &s.career.runtime.clock, day),
        None => m.date_text.clone(),
    }
}

pub fn window(s: &mut CareerScreen, state: &mut MessagesState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    // not in the original: the coach's messages of the menu shown, the club's or the national
    // team's
    let Some(coach) = s.career.world.game.human_coaches.first().copied() else {
        *open = false;
        return;
    };
    let national = brasfoot_engine::clubs::is_national_team(&s.career.world, s.club);
    if state.national != Some(national) {
        state.national = Some(national);
        state.selected = None;
    }
    let shown_list = inbox(&s.career.world, coach, national);
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    motion::dialog(ctx, "messages", open, egui::vec2(940.0, 560.0), frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::MESSAGES), &t.text("message-center-title", None)) {
            *open = false;
        }
        let Some(&newest) = shown_list.last() else {
            ui.add_space(30.0);
            ui.vertical_centered(|ui| ui.label(egui::RichText::new(t.text("message-center-empty", None)).font(theme::regular(14.0)).color(theme::MUTED)));
            return;
        };
        // the first row (the newest) is picked when the window opens
        let selected = *state.selected.get_or_insert(newest);
        if state.selected == Some(selected) && !s.career.world.coach(coach).messages[selected].read {
            s.career.read_message(coach, selected);
        }
        let height = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(380.0);
                list(s, state, ui, t, coach, &shown_list, height);
            });
            ui.add_space(14.0);
            ui.vertical(|ui| {
                ui.set_width(ui.available_width());
                if let Some(i) = state.selected {
                    shown(s, state, ui, t, coach, i, height);
                }
            });
        });
    });
}

/// `bn.Ad`: date and subject, newest first; the unread ones in bold with a dot.
fn list(s: &mut CareerScreen, state: &mut MessagesState, ui: &mut egui::Ui, t: &Translator, coach: CoachId, shown_list: &[usize], height: f32) {
    menu::panel().inner_margin(8).show(ui, |ui| {
        ui.set_width(ui.available_width());
        egui::ScrollArea::vertical().id_salt("messages-list").auto_shrink([false, false]).max_height(height - 20.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for &i in shown_list.iter().rev() {
                let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 46.0), egui::Sense::click());
                if response.clicked() {
                    state.selected = Some(i);
                    s.career.read_message(coach, i);
                }
                let m = &s.career.world.coach(coach).messages[i];
                let hover = motion::toward(ui.ctx(), response.id, response.hovered(), motion::HOVER);
                let fill = if state.selected == Some(i) { theme::SELECTION } else { motion::mix(egui::Color32::TRANSPARENT, theme::HOVER, hover) };
                let p = ui.painter();
                p.rect_filled(rect, 6.0, fill);
                if !m.read {
                    p.circle_filled(egui::pos2(rect.left() + 10.0, rect.top() + 15.0), 4.0, theme::ACCENT);
                }
                let font = if m.read { theme::regular(13.0) } else { theme::bold(13.0) };
                let room = egui::Rect::from_x_y_ranges(rect.left() + 22.0..=rect.right() - 8.0, rect.y_range());
                let mut job = egui::text::LayoutJob::simple_singleline(subject(t, &s.career.world, m), font, theme::TEXT);
                job.wrap = egui::text::TextWrapping::truncate_at_width(room.width());
                let galley = p.layout_job(job);
                p.galley(egui::pos2(room.left(), rect.top() + 6.0), galley, theme::TEXT);
                p.text(egui::pos2(room.left(), rect.bottom() - 12.0), egui::Align2::LEFT_CENTER, date(s, t, m), theme::regular(11.0), theme::MUTED);
                if response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        });
    });
}

/// `bn.vd`: the message, and the question with "Multar" and "Não Multar" (`bn.Aa`, `zZ`).
fn shown(s: &mut CareerScreen, state: &mut MessagesState, ui: &mut egui::Ui, t: &Translator, coach: CoachId, i: usize, height: f32) {
    let (title, when, text, question) = {
        let world = &s.career.world;
        let m = &world.coach(coach).messages[i];
        (subject(t, world, m), date(s, t, m), body(t, world, &s.career.runtime.clock, m), m.flag_rz)
    };
    menu::panel().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.set_min_height(height - 34.0);
        ui.label(egui::RichText::new(title).font(theme::bold(17.0)));
        ui.label(egui::RichText::new(when).font(theme::regular(12.0)).color(theme::MUTED));
        ui.add_space(12.0);
        ui.label(egui::RichText::new(text).font(theme::regular(14.0)).line_height(Some(21.0)));
        ui.add_space(16.0);
        if question {
            ui.label(egui::RichText::new(t.text("message-center-fine-question", None)).font(theme::bold(13.0)));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let club = s.career.human_club();
                if controls::button(ui, &t.text("message-center-button-fine", None), controls::Kind::Primary, true).clicked()
                    && let Some(club) = club
                    && s.career.answer_fine(club, coach, i, true)
                {
                    state.fined = Some(i);
                }
                ui.add_space(8.0);
                if controls::button(ui, &t.text("message-center-button-dont-fine", None), controls::Kind::Secondary, true).clicked()
                    && let Some(club) = club
                {
                    s.career.answer_fine(club, coach, i, false);
                }
            });
        } else if state.fined == Some(i) {
            ui.label(egui::RichText::new(t.text("message-center-fined", None)).font(theme::bold(13.0)).color(theme::GOOD));
        }
    });
}
