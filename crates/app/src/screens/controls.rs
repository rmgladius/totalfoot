//! The tabs and buttons every screen uses, one look for the whole app. The awards ceremony is the
//! reference: the active tab in gold, the main action in the accent, the others as cards. Text is
//! always the same weight, so nothing changes width when a tab is picked or hovered.

use eframe::egui::{self, Color32, Stroke, vec2};

use crate::screens::modkit::GOLD;
use crate::theme;

/// What a button is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The main action of a window or page (Fechar, Continuar, Iniciar Jogo).
    Primary,
    /// Any other action.
    Secondary,
}

/// A button: `Primary` in the accent, `Secondary` as a card with a border.
pub fn button(ui: &mut egui::Ui, text: &str, kind: Kind, enabled: bool) -> egui::Response {
    button_sized(ui, text, kind, enabled, 120.0)
}

/// A button at least `width` wide.
pub fn sized_button(ui: &mut egui::Ui, text: &str, kind: Kind, enabled: bool, width: f32) -> egui::Response {
    button_sized(ui, text, kind, enabled, width)
}

/// A compact button sized to its label (used for top-left back links).
pub fn compact_button(ui: &mut egui::Ui, text: &str, kind: Kind, enabled: bool) -> egui::Response {
    button_sized(ui, text, kind, enabled, 0.0)
}

/// A button as wide as the space it is in (the options of a choice).
pub fn wide_button(ui: &mut egui::Ui, text: &str, kind: Kind, enabled: bool) -> egui::Response {
    let width = ui.available_width();
    button_sized(ui, text, kind, enabled, width)
}

/// The − and + of a number field, as small secondary buttons.
pub fn stepper(ui: &mut egui::Ui, glyph: &str, enabled: bool) -> egui::Response {
    painted(ui, glyph, theme::bold(15.0), vec2(32.0, 32.0), Look::Secondary, enabled, "")
}

fn button_sized(ui: &mut egui::Ui, text: &str, kind: Kind, enabled: bool, width: f32) -> egui::Response {
    let look = if kind == Kind::Primary { Look::Primary } else { Look::Secondary };
    painted(ui, text, theme::bold(13.0), vec2(width, 32.0), look, enabled, "")
}

/// A tab: gold when active. A disabled one explains why on hover (`not_ported`).
pub fn tab(ui: &mut egui::Ui, text: &str, active: bool, enabled: bool, not_ported: &str) -> egui::Response {
    tab_sized(ui, text, active, enabled, not_ported, 0.0)
}

fn tab_sized(ui: &mut egui::Ui, text: &str, active: bool, enabled: bool, not_ported: &str, width: f32) -> egui::Response {
    painted(ui, text, theme::bold(12.0), vec2(width, 28.0), Look::Tab { active }, enabled, not_ported)
}

/// A choice of [`segmented`], `width` wide.
fn choice(ui: &mut egui::Ui, text: &str, active: bool, enabled: bool, tip: &str, width: f32) -> egui::Response {
    painted(ui, text, theme::bold(12.0), vec2(width, 28.0), Look::Choice { active }, enabled, tip)
}

/// How a drawn button is painted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Primary,
    Secondary,
    /// A tab: gold when on, a card when off.
    Tab { active: bool },
    /// A choice of [`segmented`]: gold when on, outlined when off, so it reads as a button on a
    /// card too (on one, the card's fill of a tab vanished).
    Choice { active: bool },
}

/// Not in the original's look (egui's own button): a button drawn here, so its text is always
/// in the middle and the mouse changes only its colors, never its size or where the text is.
/// `tip` explains a disabled button on the mouse.
fn painted(ui: &mut egui::Ui, text: &str, font: egui::FontId, min: egui::Vec2, look: Look, enabled: bool, tip: &str) -> egui::Response {
    painted_padded(ui, text, font, min, look, enabled, tip, 24.0)
}

/// [`painted`] with `pad` around the text, both sides together.
#[allow(clippy::too_many_arguments)]
fn painted_padded(ui: &mut egui::Ui, text: &str, font: egui::FontId, min: egui::Vec2, look: Look, enabled: bool, tip: &str, pad: f32) -> egui::Response {
    let ink = match (enabled, look) {
        (false, _) => theme::MUTED,
        (true, Look::Primary) => Color32::WHITE,
        (true, Look::Tab { active: true } | Look::Choice { active: true }) => theme::HEADER,
        (true, _) => theme::TEXT,
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, ink);
    let size = vec2((galley.size().x + pad).max(min.x), min.y.max(galley.size().y + 10.0));
    let (rect, response) = ui.allocate_exact_size(size, if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, text));
    if ui.is_rect_visible(rect) {
        let hot = enabled && response.hovered();
        let down = hot && response.is_pointer_button_down_on();
        let (fill, stroke, radius) = match look {
            Look::Primary if enabled => {
                let fill = if down { theme::ACCENT_DOWN } else if hot { theme::ACCENT_HOVER } else { theme::ACCENT };
                (fill, Stroke::NONE, 8.0)
            }
            Look::Tab { active: true } | Look::Choice { active: true } => (GOLD, Stroke::NONE, 6.0),
            Look::Choice { active: false } => (if hot { theme::CARD_HOVER } else { theme::PANEL_HIGH }, Stroke::new(1.0, if hot { theme::MUTED } else { theme::GRID }), 6.0),
            // a tab and a secondary button stand out on a block (the card's fill) as on the window
            Look::Tab { active: false } => (if hot { theme::CARD_HOVER } else { theme::PANEL_HIGH }, Stroke::new(1.0, theme::BORDER), 6.0),
            _ => {
                let fill = if down { theme::CARD } else if hot { theme::CARD_HOVER } else { theme::PANEL_HIGH };
                (fill, Stroke::new(1.0, if hot { theme::MUTED } else { theme::GRID }), 8.0)
            }
        };
        let p = ui.painter();
        p.rect(rect, radius, fill, stroke, egui::StrokeKind::Inside);
        let at = rect.center() - galley.size() / 2.0;
        p.galley(egui::pos2(at.x.round(), at.y.round()), galley, ink);
    }
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else if tip.is_empty() {
        response
    } else {
        response.on_hover_text(tip)
    }
}

/// A row of tabs; the index clicked, if any.
pub fn tabs(ui: &mut egui::Ui, names: &[String], active: usize) -> Option<usize> {
    let mut clicked = None;
    // not in the original: a row that would not fit gets tighter tabs before it breaks in two
    let room = ui.available_width();
    let natural = |font: &egui::FontId, pad: f32| names.iter().map(|n| ui.painter().layout_no_wrap(n.clone(), font.clone(), Color32::WHITE).size().x + pad).sum::<f32>() + 4.0 * names.len().saturating_sub(1) as f32;
    let (font, pad) = [(theme::bold(12.0), 24.0), (theme::bold(11.5), 16.0), (theme::bold(11.0), 12.0)].into_iter().find(|(f, p)| natural(f, *p) <= room).unwrap_or((theme::bold(11.0), 12.0));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, name) in names.iter().enumerate() {
            if painted_padded(ui, name, font.clone(), vec2(0.0, 28.0), Look::Tab { active: i == active }, true, "", pad).clicked() && i != active {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// Every choice of `segmented` is as wide as the widest, so the row keeps its size.
pub fn segment_width(ui: &egui::Ui, choices: &[String]) -> f32 {
    let widest = choices.iter().map(|c| ui.painter().layout_no_wrap(c.clone(), theme::bold(12.0), Color32::WHITE).size().x).fold(0.0, f32::max);
    // the drawn button's own padding (`painted`), so the choice is never wider than this
    (widest + 24.0).max(96.0)
}

/// The width `segmented` takes with these choices.
pub fn segmented_width(ui: &egui::Ui, choices: &[String]) -> f32 {
    segment_width(ui, choices) * choices.len() as f32 + 4.0 * (choices.len() as f32 - 1.0)
}

/// [`segmented`] with the choices after `max` off, each with `tip` on the mouse.
pub fn segmented_upto(ui: &mut egui::Ui, choices: &[String], selected: usize, max: usize, tip: &str) -> Option<usize> {
    let mut clicked = None;
    let width = segment_width(ui, choices);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, text) in choices.iter().enumerate() {
            let on = i <= max;
            if choice(ui, text, i == selected, on, if on { "" } else { tip }, width).clicked() && on && i != selected {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// Choices side by side, one on (an option of a form): tabs of equal width. The index clicked.
pub fn segmented(ui: &mut egui::Ui, choices: &[String], selected: usize) -> Option<usize> {
    let width = segment_width(ui, choices);
    segmented_at(ui, choices, selected, width)
}

/// [`segmented`] with each choice `width` wide, so rows of choices line up.
pub fn segmented_at(ui: &mut egui::Ui, choices: &[String], selected: usize, width: f32) -> Option<usize> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, text) in choices.iter().enumerate() {
            if choice(ui, text, i == selected, true, "", width).clicked() && i != selected {
                clicked = Some(i);
            }
        }
    });
    clicked
}
