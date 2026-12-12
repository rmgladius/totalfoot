//! The Transfer History screen (`a.hC`, "Histórico de transferências"): every club's last 200
//! transfers, or all of one club's when opened from `Times` (`a.hC(ah, 0)`, `hC.si()`).

use brasfoot_i18n::Translator;
use eframe::egui::{self, Color32};

use crate::format;
use crate::game_files::GameFiles;
use crate::glyphs;
use crate::screens::career::CareerScreen;
use crate::screens::{modkit, widgets};
use crate::{motion, theme};
use crate::screens::controls;

pub fn window(
    s: &mut CareerScreen,
    ctx: &egui::Context,
    t: &Translator,
    files: &GameFiles,
    open: &mut bool,
) {
    let frame = egui::Frame::new().fill(theme::PANEL).inner_margin(16);
    motion::dialog(ctx, "history_dialog", open, egui::vec2(780.0, 520.0), frame, |ui, open| {
        page(s, ui, t, files, Some(open));
    });
}

/// Not in the original: the window's contents in `ui`, under its own title with `open`, or as a
/// page of a window with tabs (`hub`).
pub fn page(s: &mut CareerScreen, ui: &mut egui::Ui, t: &Translator, files: &GameFiles, mut open: Option<&mut bool>) {
    if let Some(open) = open.as_deref_mut()
        && widgets::dialog_title(ui, files, Some(glyphs::HISTORY), &t.text("history-title", None))
    {
        *open = false;
    }

    // hC.mQ(): "Todos os times" and the club it was opened from
    if let Some(from) = s.history_from {
        let all = t.text("history-all-clubs", None);
        let name = s.career.world.club(from).name.clone();
        let shown = if s.history_club.is_some() { name.clone() } else { all.clone() };
        egui::ComboBox::from_id_salt("history-club").width(260.0).selected_text(shown).show_ui(ui, |ui| {
            ui.selectable_value(&mut s.history_club, None, all);
            ui.selectable_value(&mut s.history_club, Some(from), name);
        });
        ui.add_space(10.0);
    }
    let world = &s.career.world;
    // hC.si(): newest first, the club's whole list or the last 200 of everybody's; a transfer
    // whose player is gone (ap.x() null) is left out
    let club_id = s.history_club.map(|c| world.club(c).id);
    let shown: Vec<&brasfoot_model::saved::Transfer> = world
        .game
        .transfers
        .iter()
        .rev()
        .filter(|tr| tr.player.is_some())
        .filter(|tr| club_id.is_none_or(|id| tr.from_club == id || tr.to_club == id))
        .take(if club_id.is_some() { usize::MAX } else { 200 })
        .collect();
    let transfers = &shown;

    // not in the original: the list as every table of the game, sorted by a click on a title
    let club_name = |id: i32| world.game.clubs.iter().find(|&&c| world.club(c).id == id).map(|&c| world.club(c).name.clone()).unwrap_or_else(|| "--".to_string());
    let rows: Vec<Vec<modkit::Cell>> = transfers
        .iter()
        .map(|tr| {
            let player = tr.player.map(|p| world.player(p).name.clone()).unwrap_or_else(|| tr.player_number.to_string());
            vec![
                modkit::Cell::colored(format!("{:02}/{:02}/{}", tr.day, tr.month, tr.year), theme::MUTED),
                modkit::Cell::strong(player),
                club_name(tr.from_club).into(),
                club_name(tr.to_club).into(),
                modkit::Cell { text: format::money(t, tr.fee as i64), bold: true, color: Some(Color32::from_rgb(255, 235, 120)), ..Default::default() },
            ]
        })
        .collect();
    let columns = modkit::columns(t, &[("history-col-date", 90.0), ("history-col-player", 200.0), ("history-col-from", 180.0), ("history-col-to", 180.0), ("history-col-fee", 130.0)]);
    // on a page of a window with tabs, no footer of its own
    let area = modkit::rest(ui, if open.is_some() { 44.0 } else { 0.0 });
    modkit::block(ui, area, None, |ui| {
        if rows.is_empty() {
            modkit::empty_note(ui, &t.text("history-empty", None));
        } else {
            modkit::table(ui, files, "history-transfers", &columns, &rows, false);
        }
    });
    let Some(open) = open else { return };
    ui.add_space(10.0);
    crate::screens::menu::bar(ui, 34.0, |ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("history-button-close", None), controls::Kind::Primary, true).clicked() {
                *open = false;
            }
        });
    });
}
