//! The look the menus outside a career share (opening screen, saved games): a navy backdrop,
//! one centered column, and large rows to click with a drawn icon.

use std::f32::consts::TAU;

use brasfoot_i18n::Translator;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use crate::theme;

/// The icons of the menu rows, drawn in code.
#[derive(Clone, Copy)]
pub enum Glyph {
    Ball,
    Play,
    Folder,
    Import,
    File,
    Power,
    /// Stacked sheets: the layers of data sources.
    Layers,
    /// Pencil icon: the database & patch editor.
    Edit,
    /// Help and support icon.
    Help,
}

/// Fills the screen with the backdrop and runs `add_contents` in a centered column `width` wide.
pub fn page<R>(ui: &mut egui::Ui, width: f32, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(theme::OUTER))
        .show(ui, |ui| {
            backdrop(ui.painter(), ui.max_rect());
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let full = ui.available_width();
                    let width = width.min(full - 32.0);
                    ui.horizontal_top(|ui| {
                        ui.add_space((full - width) / 2.0);
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            add_contents(ui)
                        })
                        .inner
                    })
                    .inner
                })
                .inner
        })
        .inner
}

/// A soft vertical gradient with a faint glow of the accent at the top.
fn backdrop(p: &Painter, rect: Rect) {
    let top = Color32::from_rgb(0x15, 0x20, 0x37);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.right_bottom(), theme::OUTER);
    mesh.colored_vertex(rect.left_bottom(), theme::OUTER);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(Shape::mesh(mesh));
    let center = pos2(rect.center().x, rect.top() + 40.0);
    // many faint rings so the glow has no visible edge
    for i in 0..16 {
        let radius = 560.0 - i as f32 * 30.0;
        p.circle_filled(center, radius, Color32::from_rgba_unmultiplied(0x3b, 0x82, 0xf6, 2));
    }
}

/// The app's name with its mark, centered.
/// TotalFoot's logo `height` points tall, in its own proportions (776 x 192). The picture is
/// much bigger than it is shown: mipmaps keep its edges smooth when it is made small.
/// TotalFoot's logo drawn at each height it is shown at (tools/icon/icon.py, `LOGO_HEIGHTS`): shrunk
/// by the graphics card from the big one, its letters came out jagged on some screens.
const LOGOS: [(&[u8], &str); 10] = [
    (include_bytes!("../../assets/logo/logo-38.png"), "bytes://totalfoot-logo-38.png"),
    (include_bytes!("../../assets/logo/logo-48.png"), "bytes://totalfoot-logo-48.png"),
    (include_bytes!("../../assets/logo/logo-57.png"), "bytes://totalfoot-logo-57.png"),
    (include_bytes!("../../assets/logo/logo-64.png"), "bytes://totalfoot-logo-64.png"),
    (include_bytes!("../../assets/logo/logo-67.png"), "bytes://totalfoot-logo-67.png"),
    (include_bytes!("../../assets/logo/logo-76.png"), "bytes://totalfoot-logo-76.png"),
    (include_bytes!("../../assets/logo/logo-80.png"), "bytes://totalfoot-logo-80.png"),
    (include_bytes!("../../assets/logo/logo-96.png"), "bytes://totalfoot-logo-96.png"),
    (include_bytes!("../../assets/logo/logo-112.png"), "bytes://totalfoot-logo-112.png"),
    (include_bytes!("../../assets/logo/logo-128.png"), "bytes://totalfoot-logo-128.png"),
];

/// A PNG's size in pixels, from its header.
fn png_size(bytes: &[u8]) -> egui::Vec2 {
    let word = |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]) as f32;
    vec2(word(16), word(20))
}

/// The logo `height` points tall: the drawing of that many pixels of the screen, laid on whole
/// pixels so each of its pixels is one of the screen's.
pub fn logo(ui: &mut egui::Ui, height: f32) -> egui::Response {
    let ppp = ui.ctx().pixels_per_point();
    let wanted = (height * ppp).round();
    let (bytes, uri) = LOGOS.iter().find(|(b, _)| png_size(b).y >= wanted).unwrap_or(&LOGOS[LOGOS.len() - 1]);
    let pixels = png_size(bytes);
    let exact = pixels.y == wanted;
    let size = if exact { pixels / ppp } else { pixels * (height / pixels.y) };
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let min = (rect.min.to_vec2() * ppp).round() / ppp;
    let options = if exact { egui::TextureOptions::LINEAR } else { crate::game_files::FLAG_TEXTURE };
    egui::Image::from_bytes(*uri, *bytes).texture_options(options).paint_at(ui, egui::Rect::from_min_size(min.to_pos2(), size));
    response
}

pub fn brand(ui: &mut egui::Ui, t: &Translator, subtitle: Option<&str>) {
    ui.vertical_centered(|ui| {
        // TotalFoot's logo (assets/logo/, tools/icon/icon.py): the shield and the name
        logo(ui, 64.0).on_hover_text(t.text("app-title", None));
        if let Some(s) = subtitle {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(s).font(theme::regular(13.0)).color(theme::MUTED));
        }
    });
}

/// A section title over a group of rows.
pub fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(18.0);
    ui.label(egui::RichText::new(text.to_uppercase()).font(theme::bold(11.0)).color(theme::MUTED));
    ui.add_space(6.0);
}

/// A large row to click: icon, title and a line of detail. `primary` paints it in the accent.
pub fn row(ui: &mut egui::Ui, glyph_kind: Glyph, title: &str, detail: &str, primary: bool, enabled: bool) -> egui::Response {
    let height = if detail.is_empty() { 44.0 } else { 54.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), height), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, title));
    let hover = ui.ctx().animate_bool_with_time(response.id, enabled && response.hovered(), 0.12);
    let (base, lit) = if primary { (theme::ACCENT, theme::ACCENT_HOVER) } else { (theme::CARD, theme::CARD_HOVER) };
    let fill = if enabled { lerp(base, lit, hover) } else { theme::PANEL };
    let p = ui.painter();
    p.rect_filled(rect, 10.0, fill);
    if !primary {
        p.rect_stroke(rect, 10.0, Stroke::new(1.0, lerp(theme::BORDER, theme::GRID, hover)), egui::StrokeKind::Inside);
    }
    let ink = if enabled { if primary { Color32::WHITE } else { theme::TEXT } } else { theme::MUTED };
    let badge = Rect::from_center_size(pos2(rect.left() + 30.0, rect.center().y), vec2(32.0, 32.0));
    let badge_fill = if primary { Color32::from_white_alpha(36) } else { theme::ACCENT.gamma_multiply(if enabled { 0.22 } else { 0.08 }) };
    p.rect_filled(badge, 8.0, badge_fill);
    glyph(p, badge.shrink(8.0), glyph_kind, ink);
    let x = badge.right() + 12.0;
    let room = rect.right() - 16.0 - x;
    if detail.is_empty() {
        one_line(p, pos2(x, rect.center().y), title, theme::bold(14.0), ink, room);
    } else {
        one_line(p, pos2(x, rect.center().y - 8.0), title, theme::bold(14.0), ink, room);
        let detail_color = if primary { Color32::from_white_alpha(200) } else { theme::MUTED };
        one_line(p, pos2(x, rect.center().y + 9.0), detail, theme::regular(12.0), detail_color, room);
    }
    ui.add_space(6.0);
    if enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response }
}

/// Going back, at the top left.
pub fn back(ui: &mut egui::Ui, t: &Translator) -> bool {
    let label = format!("← {}", t.text("menu-back", None));
    crate::screens::controls::compact_button(ui, &label, crate::screens::controls::Kind::Secondary, true).clicked()
}

/// An error line in the theme's red, on a tinted strip.
pub fn error(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(theme::BAD.gamma_multiply(0.15))
        .stroke(Stroke::new(1.0, theme::BAD.gamma_multiply(0.5)))
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(text).color(theme::TEXT_RED));
        });
    ui.add_space(8.0);
}

/// Text on one line, vertically centered on `left_center`, cut with "…" past `width`.
fn one_line(p: &Painter, left_center: Pos2, text: &str, font: egui::FontId, color: Color32, width: f32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    let galley = p.layout_job(job);
    p.galley(left_center - vec2(0.0, galley.size().y / 2.0), galley, color);
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()), mix(a.a(), b.a()))
}

/// Draws an icon inside `rect` (a square) with `color`.
pub fn glyph(p: &Painter, rect: Rect, kind: Glyph, color: Color32) {
    let c = rect.center();
    let r = rect.width() / 2.0;
    let line = Stroke::new((r * 0.16).max(1.5), color);
    match kind {
        Glyph::Ball => {
            p.circle_stroke(c, r, line);
            let pentagon: Vec<Pos2> = (0..5).map(|i| c + polar(r * 0.42, -TAU / 4.0 + i as f32 * TAU / 5.0)).collect();
            for &corner in &pentagon {
                p.line_segment([corner, c + (corner - c) * 2.35], Stroke::new(line.width * 0.7, color));
            }
            p.add(Shape::convex_polygon(pentagon, color, Stroke::NONE));
        }
        Glyph::Play => {
            let points = vec![c + vec2(-r * 0.55, -r * 0.8), c + vec2(r * 0.85, 0.0), c + vec2(-r * 0.55, r * 0.8)];
            p.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Glyph::Folder => {
            let body = Rect::from_min_max(c + vec2(-r, -r * 0.45), c + vec2(r, r * 0.8));
            let tab = Rect::from_min_max(c + vec2(-r, -r * 0.8), c + vec2(-r * 0.1, -r * 0.3));
            p.rect_filled(tab, 2.0, color);
            p.rect_filled(body, 3.0, color);
        }
        Glyph::Import => {
            p.line_segment([c + vec2(0.0, -r), c + vec2(0.0, r * 0.3)], line);
            p.line_segment([c + vec2(-r * 0.45, -r * 0.1), c + vec2(0.0, r * 0.35)], line);
            p.line_segment([c + vec2(r * 0.45, -r * 0.1), c + vec2(0.0, r * 0.35)], line);
            let tray = [c + vec2(-r, r * 0.25), c + vec2(-r, r * 0.9), c + vec2(r, r * 0.9), c + vec2(r, r * 0.25)];
            p.add(Shape::line(tray.to_vec(), line));
        }
        Glyph::File => {
            let fold = r * 0.45;
            let outline = vec![
                c + vec2(-r * 0.75, -r),
                c + vec2(r * 0.75 - fold, -r),
                c + vec2(r * 0.75, -r + fold),
                c + vec2(r * 0.75, r),
                c + vec2(-r * 0.75, r),
            ];
            p.add(Shape::closed_line(outline, line));
            p.add(Shape::line(vec![c + vec2(r * 0.75 - fold, -r), c + vec2(r * 0.75 - fold, -r + fold), c + vec2(r * 0.75, -r + fold)], line));
        }
        Glyph::Layers => {
            // three diamonds, the top one filled
            for (i, dy) in [r * 0.45, 0.0, -r * 0.45].into_iter().enumerate() {
                let center = c + vec2(0.0, dy);
                let diamond = vec![center + vec2(-r, 0.0), center + vec2(0.0, -r * 0.45), center + vec2(r, 0.0), center + vec2(0.0, r * 0.45)];
                if i == 2 {
                    p.add(Shape::convex_polygon(diamond, color, Stroke::NONE));
                } else {
                    p.add(Shape::closed_line(diamond, line));
                }
            }
        }
        Glyph::Power => {
            let arc: Vec<Pos2> = (0..=24).map(|i| c + polar(r * 0.85, -TAU / 4.0 + TAU * 0.12 + i as f32 * TAU * 0.76 / 24.0)).collect();
            p.add(Shape::line(arc, line));
            p.line_segment([c + vec2(0.0, -r), c + vec2(0.0, -r * 0.1)], line);
        }
        Glyph::Edit => {
            // Diagonal pencil body + tip + baseline
            let body = vec![
                c + vec2(-r * 0.55, r * 0.15),
                c + vec2(r * 0.35, -r * 0.75),
                c + vec2(r * 0.75, -r * 0.35),
                c + vec2(-r * 0.15, r * 0.55),
            ];
            p.add(Shape::closed_line(body, line));
            let tip = vec![
                c + vec2(-r * 0.55, r * 0.15),
                c + vec2(-r * 0.80, r * 0.80),
                c + vec2(-r * 0.15, r * 0.55),
            ];
            p.add(Shape::convex_polygon(tip, color, Stroke::NONE));
            p.line_segment([c + vec2(-r * 0.80, r * 0.90), c + vec2(r * 0.80, r * 0.90)], line);
        }
        Glyph::Help => {
            p.circle_stroke(c, r * 0.88, line);
            let top_arc: Vec<Pos2> = (0..=12)
                .map(|i| c + vec2(0.0, -r * 0.28) + polar(r * 0.30, -TAU * 0.35 + i as f32 * TAU * 0.45 / 12.0))
                .collect();
            p.add(Shape::line(top_arc, line));
            p.line_segment([c + vec2(0.0, -r * 0.02), c + vec2(0.0, r * 0.18)], line);
            p.circle_filled(c + vec2(0.0, r * 0.50), (r * 0.13).max(1.8), color);
        }
    }
}

fn polar(radius: f32, angle: f32) -> egui::Vec2 {
    vec2(angle.cos(), angle.sin()) * radius
}

/// The top of a menu page: back link, title and a line under it. True when back was clicked.
pub fn header(ui: &mut egui::Ui, t: &Translator, title: &str, subtitle: &str, with_back: bool) -> bool {
    ui.add_space(12.0);
    let back = with_back && self::back(ui, t);
    ui.add_space(4.0);
    ui.label(egui::RichText::new(title).font(theme::bold(26.0)));
    if !subtitle.is_empty() {
        ui.label(egui::RichText::new(subtitle).font(theme::regular(13.0)).color(theme::MUTED));
    }
    ui.add_space(10.0);
    back
}

/// Not in the original: a row `height` tall with everything in its middle, so texts line up
/// with the buttons beside them (`ui.horizontal` puts a text that comes before a taller button
/// higher than it).
pub fn bar<R>(ui: &mut egui::Ui, height: f32, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let width = ui.available_width();
    ui.allocate_ui_with_layout(vec2(width, height), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_min_size(vec2(width, height));
        // egui's own widgets (lists, fields) as tall as the drawn tabs, so the row shares a center
        ui.spacing_mut().interact_size.y = (height - 4.0).clamp(20.0, 28.0);
        add_contents(ui)
    })
    .inner
}

/// Not in the original: a small tag, text on a tint of its color, drawn at its own size (a frame
/// in a centered row would take the row's whole height).
pub fn tag(ui: &mut egui::Ui, text: &str, color: Color32, size: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), theme::bold(size), color);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(12.0, 4.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 4.0, color.gamma_multiply(0.18));
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// A rounded panel for a group of settings.
pub fn panel() -> egui::Frame {
    // the same block as the windows' (modkit::card), so every screen has one kind of block
    crate::screens::modkit::card()
}

/// A panel's title, with room on the right for `add_right` (small actions).
/// The row is as tall as a button, with the title in its middle, so the title lines up with
/// the buttons beside it.
pub fn panel_title(ui: &mut egui::Ui, text: &str, add_right: impl FnOnce(&mut egui::Ui)) {
    bar(ui, 32.0, |ui| {
        ui.label(egui::RichText::new(text).font(theme::bold(15.0)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add_right);
    });
    ui.add_space(8.0);
}

/// A field's label, above the field.
pub fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).font(theme::bold(12.0)).color(theme::MUTED));
    ui.add_space(2.0);
}







/// A check box drawn like the rest of the theme.
pub fn check(ui: &mut egui::Ui, value: bool, enabled: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(vec2(18.0, 18.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    let hover = ui.ctx().animate_bool_with_time(response.id, response.hovered() && enabled, 0.1);
    let fill = if value { theme::ACCENT } else { lerp(theme::CARD, theme::PANEL_HIGH, hover) };
    let fill = if enabled { fill } else { fill.gamma_multiply(0.45) };
    ui.painter().rect_filled(rect.shrink(1.0), 4.0, fill);
    if !value {
        ui.painter().rect_stroke(rect.shrink(1.0), 4.0, Stroke::new(1.0, theme::GRID), egui::StrokeKind::Inside);
    }
    if value {
        let c = rect.center();
        let points = vec![c + vec2(-4.5, 0.0), c + vec2(-1.5, 3.5), c + vec2(4.5, -3.5)];
        ui.painter().add(Shape::line(points, Stroke::new(2.0, Color32::WHITE)));
    }
    response
}


/// A radio button drawn like the theme's check box, with its text and an optional hint below.
/// True when clicked.
pub fn radio(ui: &mut egui::Ui, on: bool, text: &str, hint: Option<&str>) -> bool {
    let response = ui
        .horizontal(|ui| {
            let (rect, response) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::click());
            let hover = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.1);
            ui.painter().circle_filled(rect.center(), 8.0, if on { theme::ACCENT } else { lerp(theme::CARD, theme::PANEL_HIGH, hover) });
            if on {
                ui.painter().circle_filled(rect.center(), 3.5, Color32::WHITE);
            } else {
                ui.painter().circle_stroke(rect.center(), 8.0, Stroke::new(1.0, theme::GRID));
            }
            ui.add_space(4.0);
            let label = ui.add(egui::Label::new(egui::RichText::new(text).size(13.0)).sense(egui::Sense::click()));
            if let Some(hint) = hint {
                ui.label(egui::RichText::new(hint).size(12.0).color(theme::MUTED));
            }
            response.clicked() || label.clicked()
        })
        .inner;
    response
}

/// A check box with its text; the text clicks it too. True when clicked.
pub fn check_row(ui: &mut egui::Ui, value: &mut bool, text: &str, enabled: bool) -> bool {
    ui.horizontal(|ui| {
        let r = check(ui, *value, enabled);
        ui.add_space(4.0);
        let color = if enabled { theme::TEXT } else { theme::MUTED };
        let label = ui.add(egui::Label::new(egui::RichText::new(text).size(13.0).color(color)).sense(if enabled { egui::Sense::click() } else { egui::Sense::hover() }));
        let clicked = enabled && (r.clicked() || label.clicked());
        if clicked {
            *value = !*value;
        }
        clicked
    })
    .inner
}
