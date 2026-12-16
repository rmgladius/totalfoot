//! The pitch the app draws for the line-up (`a.bz`) and the substitutions window (`a.cD`), in
//! the theme instead of `aicons/campo.png`, and the players on it.

use brasfoot_i18n::Translator;
use brasfoot_model::ids::PlayerId;
use brasfoot_model::player::StarLevel;
use brasfoot_model::world::World;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, pos2, vec2};

use crate::screens::widgets;
use crate::theme;

pub const TOKEN: f32 = 18.0;

/// The places 1..=25 on the original's 434x650 pitch (`components.ao.RJ`), top left of the
/// player's figure; the figure's center is 30 right and 25 down.
pub const PITCH_SLOTS: [(f32, f32); 26] = [
    (0.0, 0.0),
    (190.0, 565.0),
    (35.0, 425.0),
    (100.0, 485.0),
    (190.0, 485.0),
    (285.0, 485.0),
    (100.0, 405.0),
    (190.0, 405.0),
    (285.0, 405.0),
    (345.0, 425.0),
    (35.0, 265.0),
    (100.0, 315.0),
    (190.0, 315.0),
    (285.0, 315.0),
    (100.0, 205.0),
    (190.0, 205.0),
    (285.0, 205.0),
    (345.0, 265.0),
    (35.0, 55.0),
    (100.0, 115.0),
    (190.0, 115.0),
    (285.0, 115.0),
    (100.0, 35.0),
    (190.0, 30.0),
    (285.0, 35.0),
    (345.0, 55.0),
];

/// The center of a place (1 to 25) on a pitch drawn in `rect`.
pub fn slot_center(rect: Rect, slot: usize) -> Pos2 {
    let (x, y) = PITCH_SLOTS[slot];
    rect.min + vec2((x + 30.0) / 434.0 * rect.width(), (y + 25.0) / 650.0 * rect.height())
}

/// The pitch as the app draws it: stripes and the lines.
pub fn paint_pitch(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::PITCH_DARK);
    let inner = rect.shrink(6.0);
    let stripes = 12;
    let h = inner.height() / stripes as f32;
    for i in (0..stripes).step_by(2) {
        painter.rect_filled(Rect::from_min_size(pos2(inner.left(), inner.top() + i as f32 * h), vec2(inner.width(), h)), 0.0, theme::PITCH_LIGHT);
    }
    let line = Stroke::new(1.5, Color32::from_white_alpha(130));
    let field = rect.shrink(16.0);
    painter.rect_stroke(field, 2.0, line, egui::StrokeKind::Middle);
    painter.line_segment([field.left_center(), field.right_center()], line);
    painter.circle_stroke(field.center(), field.width() * 0.15, line);
    painter.circle_filled(field.center(), 3.0, Color32::from_white_alpha(150));
    for top in [true, false] {
        let (edge, dir) = if top { (field.top(), 1.0) } else { (field.bottom(), -1.0) };
        let area = |w: f32, h: f32| {
            let y2 = edge + dir * h;
            Rect::from_x_y_ranges(field.center().x - w / 2.0..=field.center().x + w / 2.0, edge.min(y2)..=edge.max(y2))
        };
        painter.rect_stroke(area(field.width() * 0.58, field.height() * 0.15), 0.0, line, egui::StrokeKind::Middle);
        painter.rect_stroke(area(field.width() * 0.28, field.height() * 0.055), 0.0, line, egui::StrokeKind::Middle);
        painter.circle_filled(pos2(field.center().x, edge + dir * field.height() * 0.105), 2.5, Color32::from_white_alpha(150));
    }
}

/// A player on the pitch: a disc in the position's color with his Overall (the number of the
/// squad's Overall column, `Motor.melhorValor`), his role on a tag at its top left, the name
/// under it and, if asked, his energy under the name.
#[allow(clippy::too_many_arguments)]
pub fn player_token(painter: &egui::Painter, t: &Translator, world: &World, p: PlayerId, center: Pos2, energy: bool, selected: bool, captain: bool) {
    let x = world.player(p);
    let overall = brasfoot_engine::tactics::best_value(world, p);
    let tag = widgets::role_short(t, brasfoot_engine::tactics::role(world, p));
    token_with_energy(painter, center, x.position, overall, energy.then_some(x.fitness), &x.name, Some(&tag), selected, captain);
}

/// A player on the pitch from his numbers.
#[allow(clippy::too_many_arguments)]
pub fn token_with_energy(painter: &egui::Painter, center: Pos2, position: i32, overall: i32, energy: Option<i32>, name: &str, tag: Option<&str>, selected: bool, captain: bool) {
    token_with_lead(painter, center, position, overall, energy, name, tag, selected, captain, 0.0);
}

/// [`token_with_energy`] with `lead` of room before the name, for a mark there. Returns where
/// the name's pill went.
#[allow(clippy::too_many_arguments)]
pub fn token_with_lead(painter: &egui::Painter, center: Pos2, position: i32, overall: i32, energy: Option<i32>, name: &str, tag: Option<&str>, selected: bool, captain: bool, lead: f32) -> Rect {
    painter.circle_filled(center, TOKEN, theme::position_color(position));
    let ring = if selected { Stroke::new(3.0, Color32::WHITE) } else { Stroke::new(1.5, Color32::from_white_alpha(170)) };
    painter.circle_stroke(center, TOKEN, ring);
    painter.text(center, egui::Align2::CENTER_CENTER, overall.to_string(), theme::bold(13.0), Color32::WHITE);
    let mut job = egui::text::LayoutJob::simple_singleline(name.to_owned(), theme::bold(10.0), Color32::WHITE);
    job.wrap = egui::text::TextWrapping::truncate_at_width(104.0);
    let galley = painter.layout_job(job);
    let pill = Rect::from_center_size(center + vec2(0.0, TOKEN + 10.0), galley.size() + vec2(10.0 + lead, 3.0));
    painter.rect_filled(pill, 7.0, Color32::from_black_alpha(165));
    painter.galley(pill.min + vec2(5.0 + lead, 1.5), galley, Color32::WHITE);
    if let Some(e) = energy {
        let e = e.clamp(0, 100);
        let bar_w = pill.width().max(48.0);
        let bar = Rect::from_min_size(pos2(center.x - bar_w / 2.0, pill.bottom() + 2.0), vec2(bar_w, 4.0));
        painter.rect_filled(bar, 2.0, Color32::from_black_alpha(190));
        let fill = Rect::from_min_size(bar.min, vec2(bar.width() * e as f32 / 100.0, bar.height()));
        painter.rect_filled(fill, 2.0, theme::energy_color(e));
    }
    if let Some(tag) = tag {
        role_tag(painter, center + vec2(-TOKEN * 0.95, -TOKEN * 0.8), tag);
    }
    if captain {
        let badge = center + vec2(TOKEN * 0.8, -TOKEN * 0.8);
        painter.circle_filled(badge, 7.5, theme::STAR);
        painter.text(badge, egui::Align2::CENTER_CENTER, "C", theme::bold(9.0), theme::HEADER);
    }
    pill
}

/// Not in the original: a player's star as a ring of its color (silver, gold, red) around his
/// disc; painted before the disc, so its badges stay on top.
pub fn star_ring(painter: &egui::Painter, center: Pos2, level: StarLevel) {
    if level == StarLevel::None {
        return;
    }
    painter.circle_stroke(center, TOKEN + 4.2, Stroke::new(1.0, Color32::from_black_alpha(140)));
    painter.circle_stroke(center, TOKEN + 2.2, Stroke::new(3.2, super::widgets::star_color(level)));
}

/// Not in the original: what a player gains in the match over his Overall ("+10"), on a green
/// tag whose left end is at `left`, vertically centered on `y`.
pub fn buff_tag(painter: &egui::Painter, left: f32, y: f32, buff: i32, font: f32) -> Rect {
    let galley = painter.layout_no_wrap(format!("+{buff}"), theme::bold(font), theme::HEADER);
    let rect = Rect::from_min_size(pos2(left, y - galley.size().y / 2.0 - 1.0), galley.size() + vec2(8.0, 2.0));
    painter.rect_filled(rect, rect.height() / 2.0, theme::GOOD);
    painter.galley(rect.min + vec2(4.0, 1.0), galley, theme::HEADER);
    rect
}

/// Not in the original: `count` cards of `color` fanned out from `at` (the first one's center).
pub fn cards(painter: &egui::Painter, at: Pos2, count: i32, color: Color32, size: egui::Vec2) {
    for i in 0..count.clamp(0, 3) {
        let card = Rect::from_center_size(at + vec2(i as f32 * size.x * 0.55, -(i as f32) * 1.5), size);
        painter.rect_filled(card, 1.5, color);
        painter.rect_stroke(card, 1.5, Stroke::new(0.8, Color32::from_black_alpha(160)), egui::StrokeKind::Inside);
    }
}


/// The role's tag ("VOL") centered on `center`.
fn role_tag(painter: &egui::Painter, center: Pos2, tag: &str) {
    let galley = painter.layout_no_wrap(tag.to_owned(), theme::bold(8.5), Color32::WHITE);
    let rect = Rect::from_center_size(center, galley.size() + vec2(6.0, 1.0));
    painter.rect_filled(rect, 4.0, Color32::from_black_alpha(200));
    painter.rect_stroke(rect, 4.0, Stroke::new(1.0, Color32::from_white_alpha(90)), egui::StrokeKind::Inside);
    painter.galley(rect.min + vec2(3.0, 0.5), galley, Color32::WHITE);
}

/// What the marks of a player on the pitch mean: the number in the disc is his Overall, the tag
/// his role, the bar his energy; the disc's color his position.
/// Not in the original: two rows, the marks and then the positions' colors, each mark kept
/// beside its name when a row wraps.
pub fn legend(ui: &mut egui::Ui, t: &Translator, energy: bool) {
    let label = |ui: &mut egui::Ui, key: &str| {
        ui.label(egui::RichText::new(t.text(key, None)).font(theme::regular(11.0)).color(theme::MUTED));
    };
    let item = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            add(ui);
        });
    };
    ui.spacing_mut().item_spacing.y = 2.0;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        item(ui, &mut |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
            ui.painter().circle_filled(rect.center(), 10.0, theme::position_color(3));
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "75", theme::bold(10.0), Color32::WHITE);
            label(ui, "pitch-legend-overall");
        });
        item(ui, &mut |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 22.0), egui::Sense::hover());
            role_tag(ui.painter(), rect.center(), &widgets::role_short(t, brasfoot_model::player::Role::DefensiveMidfielder));
            label(ui, "pitch-legend-role");
        });
        if energy {
            item(ui, &mut |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(30.0, 22.0), egui::Sense::hover());
                let bar = Rect::from_center_size(rect.center(), vec2(28.0, 5.0));
                ui.painter().rect_filled(bar, 2.0, Color32::from_black_alpha(190));
                ui.painter().rect_filled(Rect::from_min_size(bar.min, vec2(bar.width() * 0.7, bar.height())), 2.0, theme::energy_color(70));
                label(ui, "pitch-legend-energy");
            });
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        // full backs and centre backs share the color
        for (position, key) in [(0, "position-0"), (1, "pitch-legend-defence"), (3, "position-3"), (4, "position-4")] {
            item(ui, &mut |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(10.0, 18.0), egui::Sense::hover());
                ui.painter().circle_filled(rect.center(), 4.5, theme::position_color(position));
                label(ui, key);
            });
        }
    });
}

/// The tooltip of a player of the line-up or the substitutions: name, position and role, side
/// and age, Overall and energy, traits.
pub fn player_tooltip(ui: &mut egui::Ui, t: &Translator, world: &World, p: PlayerId) {
    use brasfoot_i18n::args;
    let x = world.player(p);
    ui.label(egui::RichText::new(&x.name).font(theme::bold(13.0)).color(theme::TEXT));
    let line = t.text("player-line", Some(&args([("position", widgets::position_with_role(t, world, p)), ("side", widgets::side_short(t, x.side)), ("age", x.age.to_string())])));
    ui.label(egui::RichText::new(line).font(theme::regular(11.0)).color(theme::MUTED));
    ui.horizontal(|ui| {
        let overall = brasfoot_engine::tactics::best_value(world, p);
        ui.label(egui::RichText::new(t.text("pitch-tip-overall", Some(&args([("value", overall)])))).font(theme::bold(12.0)).color(theme::rating_color(overall)));
        ui.add_space(6.0);
        ui.label(egui::RichText::new(t.text("pitch-tip-energy", Some(&args([("value", x.fitness)])))).font(theme::bold(12.0)).color(theme::energy_color(x.fitness)));
    });
    let traits = format!("{}/{}", widgets::trait_short(t, x.trait1), widgets::trait_short(t, x.trait2));
    ui.label(egui::RichText::new(traits).font(theme::regular(11.0)).color(theme::MUTED));
    // not in the original: where he is suspended, whatever the next match
    for line in widgets::suspension_lines(t, world, p) {
        ui.label(egui::RichText::new(line).font(theme::bold(11.0)).color(theme::BAD));
    }
}
