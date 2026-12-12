//! Not in the original: the "Códigos" window of this copy of the game. The player types a code
//! and the club he coaches gets money, or its squad gets its energy back or its injuries healed.
//! The energy and the healing also reach the squad of the national team he coaches.
//! The changes are plain edits of the world, saved with the career like any other.

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::ClubId;
use brasfoot_model::world::World;
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::screens::career::CareerScreen;
use crate::screens::{controls, form, widgets};
use crate::{format, glyphs, motion, theme};

/// What a code does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// Money into the club's cash.
    Money(i64),
    /// Every player of the squad, the youth squad and the national team's squad at full energy.
    Energy,
    /// Every injured player of the squad, the youth squad and the national team's squad healed
    /// today.
    Heal,
}

/// The codes the window takes, as the player types them (case and accents don't matter).
const CODES: [(&str, Code); 5] = [
    ("DINHEIRO", Code::Money(10_000_000)),
    ("MILIONARIO", Code::Money(100_000_000)),
    ("BILIONARIO", Code::Money(1_000_000_000)),
    ("ENERGIA", Code::Energy),
    ("CURAR", Code::Heal),
];

/// The code typed, without spaces, case or accents.
pub fn parse(text: &str) -> Option<Code> {
    let key: String = deunicode::deunicode(text).chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase();
    CODES.iter().find(|(name, _)| *name == key).map(|&(_, code)| code)
}

/// What a code did, for the window's message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Money(i64),
    Energy(usize),
    Healed(usize),
    /// Money needs a club: a national team has no cash.
    NeedsClub,
}

/// The full energy of a player (`best.F.eK`'s top, as the new season sets it).
const FULL_ENERGY: i32 = 100;

/// A code for the club and the national team the human coaches (either may be missing).
pub fn apply(world: &mut World, club: Option<ClubId>, national: Option<ClubId>, code: Code) -> Outcome {
    let mut players: Vec<_> = club.map(|c| world.club(c).squad.iter().chain(&world.club(c).youth_squad).copied().collect()).unwrap_or_default();
    // the national team's squad: players of any club, and those without one
    for &p in national.map(|t| world.club(t).squad.as_slice()).unwrap_or_default() {
        if !players.contains(&p) {
            players.push(p);
        }
    }
    match code {
        Code::Money(amount) => {
            let Some(club) = club else { return Outcome::NeedsClub };
            let c = world.club_mut(club);
            c.cash = c.cash.saturating_add(amount);
            Outcome::Money(amount)
        }
        Code::Energy => {
            let mut count = 0;
            for p in players {
                let player = world.player_mut(p);
                if player.fitness < FULL_ENERGY {
                    player.fitness = FULL_ENERGY;
                    count += 1;
                }
            }
            Outcome::Energy(count)
        }
        Code::Heal => {
            let today = world.today_millis();
            let mut count = 0;
            for &p in &players {
                if world.player(p).is_injured(today) {
                    world.player_mut(p).injured_until = 0;
                    count += 1;
                }
            }
            // a called-up player healed is back at once: the "Fim de lesão" box asks about his
            // cover now, as the day would ask tomorrow
            for c in world.mods.national_covers.iter_mut() {
                if Some(c.team) == national && !c.back && players.contains(&c.injured) {
                    c.back = true;
                }
            }
            Outcome::Healed(count)
        }
    }
}

#[derive(Default)]
pub struct CodesState {
    text: String,
    /// The message of the last code: its text and whether it was refused.
    feedback: Option<(String, bool)>,
    focused: bool,
}

pub fn window(s: &mut CareerScreen, state: &mut CodesState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    motion::dialog(ctx, "codes", open, egui::vec2(460.0, 240.0), frame, |ui, open| page(s, state, ui, t, files, Some(open)));
}

/// Not in the original: the window's contents in `ui`, under its own title with `open`, or as a
/// page of a window with tabs (`hub`).
pub fn page(s: &mut CareerScreen, state: &mut CodesState, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, open: Option<&mut bool>) {
    // as a tab, the cash right under the code, not at the foot of a big window
    let tab = open.is_none();
    if let Some(open) = open {
        if widgets::dialog_title(ui, files, Some(glyphs::KEY), &t.text("codes-title", None)) {
            *open = false;
        }
    }
    let club = s.career.human_club();
    let national = s.career.human_national_team().map(|(_, team)| team);
    if club.is_none() && national.is_none() {
        form::feedback(ui, &t.text("codes-no-club", None), true);
        return;
    }
    ui.label(egui::RichText::new(t.text("codes-intro", None)).font(theme::regular(13.0)).color(theme::MUTED));
    ui.add_space(10.0);
    let mut activate = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let edit = egui::TextEdit::singleline(&mut state.text)
            .id_salt("codes-text")
            .hint_text(t.text("codes-placeholder", None))
            .font(theme::bold(15.0))
            .char_limit(32)
            // as a tab, in a block over the window's width: the field keeps a code's size
            .desired_width(if tab { (ui.available_width() - 130.0).min(420.0) } else { ui.available_width() - 130.0 })
            // as tall as the button beside it
            .margin(egui::vec2(10.0, 7.0));
        let response = ui.add(edit);
        if !state.focused {
            response.request_focus();
            state.focused = true;
        }
        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            activate = true;
            response.request_focus();
        }
        if controls::button(ui, &t.text("codes-activate", None), controls::Kind::Primary, !state.text.trim().is_empty()).clicked() {
            activate = true;
        }
    });
    if activate && !state.text.trim().is_empty() {
        state.feedback = Some(match parse(&state.text) {
            Some(code) => {
                let outcome = apply(&mut s.career.world, club, national, code);
                (message(t, &s.career.world, club, national.is_some(), outcome), outcome == Outcome::NeedsClub)
            }
            None => (t.text("codes-invalid", None), true),
        });
        state.text.clear();
    }
    ui.add_space(10.0);
    if let Some((text, problem)) = &state.feedback {
        let color = if *problem { theme::TEXT_RED } else { theme::TEXT_GREEN };
        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::bold(13.0)).color(color)).wrap());
    }
    let Some(club) = club else { return };
    let cash = format::money(t, s.career.world.club(club).cash);
    let line = egui::RichText::new(t.text("codes-cash", Some(&args([("club", s.career.world.club(club).name.clone()), ("cash", cash)])))).font(theme::regular(12.0)).color(theme::MUTED);
    if tab {
        ui.add_space(6.0);
        ui.label(line);
    } else {
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.label(line);
        });
    }
}

fn message(t: &Translator, world: &World, club: Option<ClubId>, national: bool, outcome: Outcome) -> String {
    let club_name = club.map(|c| world.club(c).name.clone()).unwrap_or_default();
    match outcome {
        // format::money ends with a space when the second part is zero ("10 milhões ")
        Outcome::Money(amount) => t.text("codes-money", Some(&args([("amount", format::money(t, amount).trim_end().to_owned()), ("club", club_name)]))),
        Outcome::Energy(0) if national => t.text("codes-energy-none-national", None),
        Outcome::Energy(0) => t.text("codes-energy-none", None),
        Outcome::Energy(count) => t.text("codes-energy", Some(&args([("count", count as i64)]))),
        Outcome::Healed(0) if national => t.text("codes-heal-none-national", None),
        Outcome::Healed(0) => t.text("codes-heal-none", None),
        Outcome::Healed(count) => t.text("codes-heal", Some(&args([("count", count as i64)]))),
        Outcome::NeedsClub => t.text("codes-needs-club", None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_read_without_case_accents_or_spaces() {
        assert_eq!(parse("dinheiro"), Some(Code::Money(10_000_000)));
        assert_eq!(parse("  Milionário "), Some(Code::Money(100_000_000)));
        assert_eq!(parse("BILIONÁRIO"), Some(Code::Money(1_000_000_000)));
        assert_eq!(parse("energia"), Some(Code::Energy));
        assert_eq!(parse("Curar"), Some(Code::Heal));
    }

    #[test]
    fn an_unknown_code_is_refused() {
        assert_eq!(parse("abracadabra"), None);
        assert_eq!(parse(""), None);
    }
}
