//! The look the mod's own windows share (`bfmod.CerimoniaDialog`'s gold over navy): tables,
//! tabs, cards, buttons and the messages of their `JOptionPane`s, drawn inside the app.

use brasfoot_i18n::Translator;
use eframe::egui::{self, Color32, Stroke, pos2, vec2};

use crate::game_files::GameFiles;
use crate::screens::form::{Question, Reply};
use crate::screens::widgets;
use crate::theme;

/// `OURO`, `OURO_ESCURO`
pub const GOLD: Color32 = Color32::from_rgb(232, 190, 80);
pub const GOLD_DARK: Color32 = Color32::from_rgb(150, 115, 30);
/// `VERDE`, `AZUL_CLARO`, the mod's red (`0xe5484d`)
pub const GREEN: Color32 = Color32::from_rgb(90, 200, 120);
pub const LIGHT_BLUE: Color32 = Color32::from_rgb(110, 180, 245);
pub const RED: Color32 = Color32::from_rgb(0xe5, 0x48, 0x4d);
/// `#b8c0cc`, the soft lines inside the cards
pub const SOFT: Color32 = Color32::from_rgb(0xb8, 0xc0, 0xcc);

/// A cell: its text and, for a name, the country's flag (`Bandeira`).
#[derive(Clone, Default)]
pub struct Cell {
    pub text: String,
    pub flag: Option<i32>,
    /// A color of its own (the mod's green and red numbers).
    pub color: Option<Color32>,
    pub bold: bool,
    /// Aligned to the right (`direita(tabela, colunas)`).
    pub right: bool,
}
impl Cell {
    pub fn colored(text: impl Into<String>, color: Color32) -> Self {
        Cell { text: text.into(), color: Some(color), ..Default::default() }
    }

    pub fn strong(text: impl Into<String>) -> Self {
        Cell { text: text.into(), bold: true, ..Default::default() }
    }

    /// The same cell aligned to the right.
    pub fn right(mut self) -> Self {
        self.right = true;
        self
    }


    pub fn flagged(text: impl Into<String>, country: i32) -> Self {
        Cell { text: text.into(), flag: Some(country), ..Default::default() }
    }
}
impl<T: ToString> From<T> for Cell {
    fn from(v: T) -> Self {
        Cell { text: v.to_string(), ..Default::default() }
    }
}
/// `Renderizador`: numbers (`[×-]?[\d.,]*`) centered, the rest on the left.
pub fn is_number(text: &str) -> bool {
    let rest = text.strip_prefix('×').or_else(|| text.strip_prefix('-')).unwrap_or(text);
    rest.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',')
}
/// `tabela(model, destacarPrimeiro, larguras...)`: the original's widths spread over the space,
/// rows of 24 in alternating shades, the first row in gold when it is the winner.
pub fn table(ui: &mut egui::Ui, files: &GameFiles, id: &str, columns: &[(String, f32)], rows: &[Vec<Cell>], highlight_first: bool) {
    // not in the mod: a table out of a block has a border of its own
    if !in_block() {
        table_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            inside_block(|| table(ui, files, id, columns, rows, highlight_first));
        });
        return;
    }
    let width = ui.available_width();
    // the rows leave the scroll bar its lane when they scroll
    let lane = if rows.len() as f32 * 24.0 > ui.available_height() - 28.0 { ui.spacing().scroll.allocated_width() } else { 0.0 };
    let total: f32 = columns.iter().map(|c| c.1).sum();
    let widths: Vec<f32> = columns.iter().map(|c| c.1 * (width - lane) / total).collect();
    let (header, _) = ui.allocate_exact_size(vec2(width, 26.0), egui::Sense::hover());
    ui.painter().rect_filled(header, 6.0, theme::HEADER);
    // not in the mod: a click on a title sorts the rows by its column, another turns it round
    let sort_id = egui::Id::unique((id, "table-sort"));
    let mut sort: Option<(usize, bool)> = ui.data(|d| d.get_temp(sort_id)).flatten();
    let mut x = header.left();
    for (j, ((title, _), w)) in columns.iter().zip(&widths).enumerate() {
        let cell = egui::Rect::from_min_size(pos2(x, header.top()), vec2(*w, header.height()));
        x += w;
        if header_click(ui, id, j, cell, rows) {
            sort = next_sort(sort, j, rows);
        }
        // a column of numbers has its title centered too
        let numeric = rows.first().and_then(|r| r.get(j)).is_some_and(|c| c.flag.is_none() && !c.text.is_empty() && is_number(&c.text));
        let painter = ui.painter().with_clip_rect(cell);
        let text = if numeric {
            painter.text(cell.center(), egui::Align2::CENTER_CENTER, title, theme::bold(12.0), GOLD)
        } else {
            painter.text(pos2(cell.left() + 6.0, cell.center().y), egui::Align2::LEFT_CENTER, title, theme::bold(12.0), GOLD)
        };
        if let Some((_, descending)) = sort.filter(|&(c, _)| c == j) {
            sort_arrow(&painter, pos2((text.right() + 8.0).min(cell.right() - 5.0), cell.center().y), descending);
        }
    }
    ui.data_mut(|d| d.insert_temp(sort_id, sort));
    let order = sorted_order(rows, sort);
    ui.add_space(2.0);
    ui.spacing_mut().item_spacing.y = 0.0;
    egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show_rows(ui, 24.0, rows.len(), |ui, range| {
        for k in range {
            let i = order[k];
            let row = &rows[i];
            let (rect, response) = ui.allocate_exact_size(vec2(width - lane, 24.0), egui::Sense::hover());
            let base = if k % 2 == 1 { theme::ROW_ALT } else { theme::PANEL };
            ui.painter().rect_filled(rect, 4.0, if response.hovered() { theme::HOVER } else { base });
            let winner = highlight_first && i == 0;
            let mut x = rect.left();
            for (cell, w) in row.iter().zip(&widths) {
                let area = egui::Rect::from_min_size(pos2(x, rect.top()), vec2(*w, rect.height()));
                x += w;
                let mut left = area.left() + 6.0;
                if let Some(country) = cell.flag {
                    let r = egui::Rect::from_center_size(pos2(left + 9.0, area.center().y), vec2(18.0, 18.0));
                    widgets::paint_jar_image(ui, files, &format!("aflags/{country}.png"), r);
                    left += 24.0;
                }
                let font = if winner || cell.bold { theme::bold(13.0) } else { theme::regular(13.0) };
                let color = cell.color.unwrap_or(if winner { GOLD } else { theme::TEXT });
                // a text wider than its column ends in an ellipsis, as Swing's labels do
                let mut job = egui::text::LayoutJob::simple_singleline(cell.text.clone(), font, color);
                job.wrap = egui::text::TextWrapping::truncate_at_width((area.right() - left - 4.0).max(8.0));
                let galley = ui.painter().layout_job(job);
                let at = if cell.flag.is_none() && is_number(&cell.text) {
                    pos2(area.center().x - galley.size().x / 2.0, area.center().y - galley.size().y / 2.0)
                } else {
                    pos2(left, area.center().y - galley.size().y / 2.0)
                };
                ui.painter().galley(at, galley, color);
            }
        }
    });
}

/// Not in the mod: a block of a window laid at a given place (the stadium's cards): the card's
/// fill and border, the title in gold, then its contents inside the margin.
pub fn block(ui: &mut egui::Ui, rect: egui::Rect, title: Option<&str>, add: impl FnOnce(&mut egui::Ui)) {
    block_filled(ui, rect, title, theme::CARD, add);
}

/// [`block`] on another fill (a form's fields need the window's own to stand out).
pub fn block_filled(ui: &mut egui::Ui, rect: egui::Rect, title: Option<&str>, fill: Color32, add: impl FnOnce(&mut egui::Ui)) {
    ui.painter().rect(rect, 8.0, fill, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
    let inner = rect.shrink2(vec2(12.0, 10.0));
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::top_down(egui::Align::Min)));
    child.set_clip_rect(inner.expand(2.0).intersect(ui.clip_rect()));
    if let Some(text) = title {
        block_title(&mut child, text);
    }
    inside_block(|| add(&mut child));
}

thread_local! {
    static BLOCK_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Runs `add` as the contents of a bordered block: a table in it draws no border of its own.
pub fn inside_block<R>(add: impl FnOnce() -> R) -> R {
    BLOCK_DEPTH.with(|d| d.set(d.get() + 1));
    let out = add();
    BLOCK_DEPTH.with(|d| d.set(d.get() - 1));
    out
}

pub fn in_block() -> bool {
    BLOCK_DEPTH.with(|d| d.get() > 0)
}

/// Not in the mod: the border of a table laid straight in a window, as a block's: the panel's
/// fill (the rows' own), the border, the corners rounded.
pub fn table_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(8).inner_margin(6)
}

/// A table a screen draws itself, with its title (gold capitals, as a block's), in
/// [`table_frame`] unless it is already in a block.
pub fn framed<R>(ui: &mut egui::Ui, title: Option<&str>, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    if in_block() {
        if let Some(text) = title {
            block_title(ui, text);
        }
        return add(ui);
    }
    table_frame()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(text) = title {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.add_space(4.0);
                    block_title(ui, text);
                });
            }
            inside_block(|| add(ui))
        })
        .inner
}

/// Not in the mod: a row of figures over the whole width, each in a card of the same size: its
/// name above, the value big below.
pub fn stat_tiles(ui: &mut egui::Ui, tiles: &[(String, String)]) {
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 60.0), egui::Sense::hover());
    let shares = vec![0.0; tiles.len()];
    for ((label, value), r) in tiles.iter().zip(split_columns(row, &shares, 10.0)) {
        ui.painter().rect(r, 8.0, theme::CARD, Stroke::new(1.0, theme::BORDER), egui::StrokeKind::Inside);
        let painter = ui.painter().with_clip_rect(r.shrink(2.0));
        painter.text(r.left_top() + vec2(14.0, 10.0), egui::Align2::LEFT_TOP, label, theme::regular(11.5), theme::MUTED);
        painter.text(r.left_bottom() + vec2(14.0, -9.0), egui::Align2::LEFT_BOTTOM, value, theme::bold(19.0), Color32::WHITE);
    }
}

/// An empty block's line, centered.
pub fn empty_note(ui: &mut egui::Ui, text: &str) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.add(egui::Label::new(egui::RichText::new(text).font(theme::regular(13.0)).color(theme::MUTED)).wrap());
    });
}

/// The room left in `ui`, taken whole; `keep` is left free at its bottom.
pub fn rest(ui: &mut egui::Ui, keep: f32) -> egui::Rect {
    let r = ui.available_rect_before_wrap();
    let r = egui::Rect::from_min_max(r.min, egui::pos2(r.right(), (r.bottom() - keep).max(r.top())));
    ui.allocate_rect(r, egui::Sense::hover());
    r
}

/// `rect` cut in columns side by side: each share of the width (0 takes what is left), `gap` apart.
pub fn split_columns(rect: egui::Rect, shares: &[f32], gap: f32) -> Vec<egui::Rect> {
    split(rect.width(), shares, gap).into_iter().map(|(x, w)| egui::Rect::from_min_size(pos2(rect.left() + x, rect.top()), vec2(w, rect.height()))).collect()
}

/// `rect` cut in rows: each height (a fraction up to 1, a size in points above it, 0 takes what is
/// left), `gap` apart.
pub fn split_rows(rect: egui::Rect, shares: &[f32], gap: f32) -> Vec<egui::Rect> {
    split(rect.height(), shares, gap).into_iter().map(|(y, h)| egui::Rect::from_min_size(pos2(rect.left(), rect.top() + y), vec2(rect.width(), h))).collect()
}

fn split(total: f32, shares: &[f32], gap: f32) -> Vec<(f32, f32)> {
    let room = total - gap * (shares.len().saturating_sub(1)) as f32;
    let size = |s: f32| if s <= 1.0 { s * room } else { s };
    let fixed: f32 = shares.iter().map(|&s| size(s)).sum();
    let flex = shares.iter().filter(|&&s| s == 0.0).count().max(1) as f32;
    let mut at = 0.0;
    shares
        .iter()
        .map(|&s| {
            let w = if s == 0.0 { ((room - fixed) / flex).max(0.0) } else { size(s) };
            let out = (at, w);
            at += w + gap;
            out
        })
        .collect()
}

/// A table's column titles from their keys and the original's widths.
pub fn columns(t: &Translator, specs: &[(&str, f32)]) -> Vec<(String, f32)> {
    specs.iter().map(|(key, w)| (t.text(key, None), *w)).collect()
}

/// Not in the mod: the block of every window, laid in the flow: [`card`]'s fill and border over
/// the whole width, the title in gold capitals (as [`block`]'s), then the contents. With
/// `fill`, it grows down to the bottom of the room left.
pub fn boxed<R>(ui: &mut egui::Ui, title: Option<&str>, fill: bool, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let bottom = ui.max_rect().bottom();
    card()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if fill {
                // the card's lower margin and border
                ui.set_min_height((bottom - ui.min_rect().top() - 11.0).max(0.0));
            }
            if let Some(text) = title {
                block_title(ui, text);
            }
            inside_block(|| add(ui))
        })
        .inner
}

/// A block's title: gold capitals, then a gap.
pub fn block_title(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text.to_uppercase()).font(theme::bold(12.5)).color(GOLD));
    ui.add_space(8.0);
}

/// Not in the mod: a form's line, its label in a column `width` wide, so the fields of the lines
/// start at the same place. [`label_width`] gives the column.
pub fn field_row(ui: &mut egui::Ui, label: &str, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.allocate_ui_with_layout(vec2(width, 28.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.set_min_size(vec2(width, 28.0));
            ui.label(egui::RichText::new(label).font(theme::regular(12.0)).color(theme::MUTED));
        });
        add(ui);
    });
}

/// The column of [`field_row`]'s labels: the widest and a gap.
pub fn label_width(ui: &egui::Ui, labels: &[String]) -> f32 {
    labels.iter().map(|l| ui.painter().layout_no_wrap(l.clone(), theme::regular(12.0), Color32::WHITE).size().x).fold(0.0, f32::max) + 12.0
}

/// Not in the mod: the frame of every window: the window's fill, its border and corners, and the
/// room inside.
pub fn window_frame() -> egui::Frame {
    egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16)
}

/// `card()`: a panel with the border of the mod's cards.
pub fn card() -> egui::Frame {
    egui::Frame::new().fill(theme::CARD).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(8).inner_margin(egui::Margin::symmetric(12, 10))
}

/// Not in the mod: where the last card of a tab's column ends, so the columns end together: the
/// bottom of the room the tab is shown in (its scroll area), from the tab's top.
pub fn tab_bottom(ui: &egui::Ui) -> f32 {
    ui.cursor().top() + ui.clip_rect().height() - 2.0
}

/// Inside a card: grows it down to `bottom` when its contents end above it.
pub fn stretch(ui: &mut egui::Ui, bottom: f32) {
    // the card's lower margin and border
    let height = bottom - ui.min_rect().top() - 11.0;
    if height > 0.0 {
        ui.set_min_height(height);
    }
}

/// An item inside a card (`FUNDO_TABELA` with a thin border); `border` lights it.
pub fn item(border: Option<Color32>, fill: Option<Color32>) -> egui::Frame {
    egui::Frame::new()
        .fill(fill.unwrap_or(theme::PANEL))
        .stroke(Stroke::new(1.0, border.unwrap_or(theme::BORDER)))
        .corner_radius(6)
        .inner_margin(egui::Margin::symmetric(10, 7))
}

/// A card's title in gold.
pub fn title(ui: &mut egui::Ui, text: &str, size: f32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(theme::bold(size)).color(GOLD)).wrap());
}

/// A line of text that wraps.
pub fn text(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(theme::regular(size)).color(color)).wrap());
}

/// A line in bold that wraps.
pub fn strong(ui: &mut egui::Ui, text: &str, size: f32, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(theme::bold(size)).color(color)).wrap());
}



/// A number field with `-` and `+` (`JSpinner` with a `SpinnerNumberModel`). True when changed.
pub fn spinner(ui: &mut egui::Ui, value: &mut i64, min: i64, max: i64, step: i64, enabled: bool) -> bool {
    let before = *value;
    ui.add_enabled_ui(enabled, |ui| {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if crate::screens::controls::stepper(ui, "−", enabled).clicked() {
                *value = (*value - step).max(min);
            }
            ui.add(egui::DragValue::new(value).range(min..=max).speed(step as f64 / 10.0).min_decimals(0));
            if crate::screens::controls::stepper(ui, "+", enabled).clicked() {
                *value = (*value + step).min(max);
            }
        });
    });
    *value = (*value).clamp(min, max);
    *value != before
}

/// A `JOptionPane` of a mod window over it: a card with the title, the text and its buttons.
/// The reply once a button is clicked; the question is gone then.
pub fn question_overlay(ctx: &egui::Context, t: &Translator, id: &str, question: &mut Option<Question>) -> Option<Reply> {
    let q = question.as_ref()?;
    let mut reply = None;
    let screen = ctx.content_rect();
    // a click outside answers as Esc does
    let outside = egui::Area::new(egui::Id::unique((id, "question-backdrop"))).order(egui::Order::Tooltip).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(90));
        response.clicked()
    });
    egui::Area::new(egui::Id::unique((id, "question"))).order(egui::Order::Tooltip).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16).show(ui, |ui| {
            ui.set_width(420.0);
            reply = crate::screens::form::question(ui, t, q);
        });
    });
    if reply.is_none() && (outside.inner || ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
        reply = Some(if q.yes_no { Reply::No } else { Reply::Ok });
    }
    if reply.is_some() {
        *question = None;
    }
    reply
}

/// A message (`showMessageDialog`) to show over a mod window.
pub fn message(title: String, text: String) -> Question {
    Question { title, text, yes_no: false }
}

/// A confirmation (`showConfirmDialog` with Sim and Não).
pub fn confirm(title: String, text: String) -> Question {
    Question { title, text, yes_no: true }
}

/// `table` whose rows are picked by a click (`JTable` with a single selection); the selected row
/// is lit. `height` bounds it; the rows scroll inside.
pub fn select_table(ui: &mut egui::Ui, files: &GameFiles, id: &str, columns: &[(String, f32)], rows: &[Vec<Cell>], selected: &mut Option<usize>, height: f32) {
    // not in the mod: the headers sort the rows, by what each cell reads
    let keys: Vec<Vec<SortKey>> = rows.iter().map(|r| r.iter().map(|c| sort_key(&c.text)).collect()).collect();
    let sort_id = egui::Id::unique((id, "table-sort"));
    let mut sort: Option<(usize, bool)> = ui.data(|d| d.get_temp(sort_id)).flatten();
    select_table_sorting(ui, files, id, columns, rows, Some((&keys, &mut sort)), selected, height);
    ui.data_mut(|d| d.insert_temp(sort_id, sort));
}

/// A click on a table's title cell; it lights up under the mouse.
fn header_click(ui: &mut egui::Ui, id: &str, column: usize, cell: egui::Rect, rows: &[Vec<Cell>]) -> bool {
    if rows.len() < 2 {
        return false;
    }
    let response = ui.interact(cell, egui::Id::unique((id, "sort", column)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.hovered() {
        ui.painter().rect_filled(cell.shrink(1.0), 4.0, theme::HOVER);
    }
    response.clicked()
}

/// The order after a click on `column`: by it (numbers from the biggest, texts from A), the
/// other way round on a second click.
fn next_sort(sort: Option<(usize, bool)>, column: usize, rows: &[Vec<Cell>]) -> Option<(usize, bool)> {
    match sort {
        Some((c, descending)) if c == column => Some((c, !descending)),
        _ => {
            let numbers = rows.iter().filter_map(|r| r.get(column)).any(|c| matches!(sort_key(&c.text), SortKey::Number(_)));
            Some((column, numbers))
        }
    }
}

/// The rows' indices in the order shown (stable: equal rows keep their order; empty cells last).
fn sorted_order(rows: &[Vec<Cell>], sort: Option<(usize, bool)>) -> Vec<usize> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if let Some((c, descending)) = sort {
        let keys: Vec<SortKey> = rows.iter().map(|r| r.get(c).map_or(SortKey::Missing, |x| sort_key(&x.text))).collect();
        order.sort_by(|&a, &b| compare_keys(&keys[a], &keys[b], descending));
    }
    order
}

fn compare_keys(a: &SortKey, b: &SortKey, descending: bool) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (a, b) {
        (SortKey::Missing, SortKey::Missing) => Ordering::Equal,
        (SortKey::Missing, _) => Ordering::Greater,
        (_, SortKey::Missing) => Ordering::Less,
        _ => {
            let o = a.compare(b);
            if descending { o.reverse() } else { o }
        }
    }
}

/// Not in the mod: the title row of a table a screen draws itself (crests, bars), with the look
/// and the sorting of [`table`]: a click sorts by the column, another turns it round. `keys` has a
/// value per cell; returns the rows' indices in the order to draw them.
pub fn sort_header(ui: &mut egui::Ui, id: &str, columns: &[(String, f32)], widths: &[f32], keys: &[Vec<SortKey>]) -> Vec<usize> {
    sort_header_after(ui, id, 0.0, columns, widths, keys).0
}

/// [`sort_header`] with `lead` points at its left that sort nothing (a tick box's column);
/// also returns the title row's rect.
pub fn sort_header_after(ui: &mut egui::Ui, id: &str, lead: f32, columns: &[(String, f32)], widths: &[f32], keys: &[Vec<SortKey>]) -> (Vec<usize>, egui::Rect) {
    // the title row runs over the whole width, the scroll bar's lane too
    let width: f32 = (lead + widths.iter().sum::<f32>()).max(ui.available_width());
    let (header, _) = ui.allocate_exact_size(vec2(width, 26.0), egui::Sense::hover());
    ui.painter().rect_filled(header, 6.0, theme::HEADER);
    let sort_id = egui::Id::unique((id, "table-sort"));
    let mut sort: Option<(usize, bool)> = ui.data(|d| d.get_temp(sort_id)).flatten();
    let mut x = header.left() + lead;
    for (j, ((title, _), w)) in columns.iter().zip(widths).enumerate() {
        let cell = egui::Rect::from_min_size(pos2(x, header.top()), vec2(*w, header.height()));
        x += w;
        if keys.len() > 1 {
            let response = ui.interact(cell, egui::Id::unique((id, "sort", j)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.hovered() {
                ui.painter().rect_filled(cell.shrink(1.0), 4.0, theme::HOVER);
            }
            if response.clicked() {
                let numbers = keys.iter().filter_map(|k| k.get(j)).any(|k| matches!(k, SortKey::Number(_)));
                sort = match sort {
                    Some((c, descending)) if c == j => Some((c, !descending)),
                    _ => Some((j, numbers)),
                };
            }
        }
        let painter = ui.painter().with_clip_rect(cell);
        let text = painter.text(pos2(cell.left() + 6.0, cell.center().y), egui::Align2::LEFT_CENTER, title, theme::bold(12.0), GOLD);
        if let Some((_, descending)) = sort.filter(|&(c, _)| c == j) {
            sort_arrow(&painter, pos2((text.right() + 8.0).min(cell.right() - 5.0), cell.center().y), descending);
        }
    }
    ui.data_mut(|d| d.insert_temp(sort_id, sort));
    let mut order: Vec<usize> = (0..keys.len()).collect();
    if let Some((c, descending)) = sort {
        order.sort_by(|&a, &b| match (keys[a].get(c), keys[b].get(c)) {
            (Some(x), Some(y)) => compare_keys(x, y, descending),
            _ => std::cmp::Ordering::Equal,
        });
    }
    (order, header)
}

/// The room the scroll bar takes at the right of `count` rows `row` high that scroll in
/// `height`; none when they all fit.
pub fn lane(ui: &egui::Ui, count: usize, row: f32, height: f32) -> f32 {
    if count as f32 * row > height { ui.spacing().scroll.allocated_width() } else { 0.0 }
}

/// Widths spread over `width` in the proportions of the original's.
pub fn spread(columns: &[(String, f32)], width: f32) -> Vec<f32> {
    let total: f32 = columns.iter().map(|c| c.1).sum::<f32>().max(1.0);
    columns.iter().map(|c| c.1 * width / total).collect()
}

/// The small triangle of the sorted column.
fn sort_arrow(painter: &egui::Painter, c: egui::Pos2, descending: bool) {
    let (tip, base) = if descending { (3.0, -3.0) } else { (-3.0, 3.0) };
    let points = vec![c + vec2(-3.0, base), c + vec2(3.0, base), c + vec2(0.0, tip)];
    painter.add(egui::Shape::convex_polygon(points, GOLD, Stroke::NONE));
}

/// What a cell is sorted by, from its text: a date, an amount ("1 milhão 172 mil", "1,2 mi",
/// "555 mil", "17.826"), a count of stars, a number with a unit ("85%", "3º", "5 / 20"), or else
/// the text itself, without accents.
pub fn sort_key(text: &str) -> SortKey {
    let t = text.trim();
    if t.is_empty() || matches!(t, "-" | "--" | "—" | "–" | "?") {
        return SortKey::Missing;
    }
    if t.chars().all(|c| c == '★' || c == '☆' || c.is_whitespace()) {
        return SortKey::Number(t.chars().filter(|&c| c == '★').count() as f64);
    }
    // dd/mm/yyyy, with a time after it maybe
    let bytes: Vec<char> = t.chars().collect();
    for start in 0..bytes.len() {
        let w: String = bytes[start..].iter().take(10).collect();
        if w.len() == 10 && w.as_bytes()[2] == b'/' && w.as_bytes()[5] == b'/' {
            let (d, m, y) = (w[0..2].parse::<f64>(), w[3..5].parse::<f64>(), w[6..10].parse::<f64>());
            if let (Ok(d), Ok(m), Ok(y)) = (d, m, y) {
                let rest: String = bytes[start + 10..].iter().collect();
                let time = rest.trim().split(':').take(2).filter_map(|x| x.trim().parse::<f64>().ok()).fold(0.0, |a, v| a * 60.0 + v);
                return SortKey::Number(((y * 100.0 + m) * 100.0 + d) * 10_000.0 + time);
            }
        }
    }
    if let Some(n) = amount(t) {
        return SortKey::Number(n);
    }
    SortKey::Text(fold(t))
}

/// An amount or a number with its unit; None when the text has words beyond the units.
fn amount(t: &str) -> Option<f64> {
    let chars: Vec<char> = t.to_lowercase().chars().collect();
    let units: [(&str, f64); 10] = [("milhões", 1e6), ("milhão", 1e6), ("bilhões", 1e9), ("bilhão", 1e9), ("mil", 1e3), ("mi", 1e6), ("bi", 1e9), ("m", 1e6), ("k", 1e3), ("b", 1e9)];
    let (mut total, mut found, mut sign, mut i) = (0.0, false, 1.0, 0);
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.' || chars[i] == ',') {
                i += 1;
            }
            let mut n = number(&chars[start..i].iter().collect::<String>())?;
            // the unit right after it, if any
            let mut j = i;
            while j < chars.len() && chars[j] == ' ' {
                j += 1;
            }
            for (word, factor) in units {
                let w: Vec<char> = word.chars().collect();
                let end = j + w.len();
                if end <= chars.len() && chars[j..end] == w[..] && chars.get(end).is_none_or(|c| !c.is_alphabetic()) {
                    n *= factor;
                    i = end;
                    break;
                }
            }
            total += sign * n;
            sign = 1.0;
            if found || chars.contains(&'/') {
                // "5 / 20": the first number counts
                return Some(total);
            }
            found = true;
        } else if c == '-' || c == '−' || c == '–' {
            sign = -1.0;
            i += 1;
        } else if c.is_whitespace() || "r$%º°ª+~×x/()".contains(c) {
            i += 1;
        } else {
            return None;
        }
    }
    found.then_some(total)
}

/// "17.826" (thousands), "1,5" or "1.1" (decimals).
fn number(digits: &str) -> Option<f64> {
    let d = digits.trim_end_matches(['.', ',']);
    if d.contains(',') {
        return d.replace('.', "").replace(',', ".").parse().ok();
    }
    let groups: Vec<&str> = d.split('.').collect();
    if groups.len() > 1 && groups[1..].iter().all(|g| g.len() == 3) {
        return d.replace('.', "").parse().ok();
    }
    d.parse().ok()
}

/// A text for sorting: lower case, without accents.
fn fold(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Not in the mod (its tables don't sort): what a cell is sorted by.
#[derive(Clone, Debug)]
pub enum SortKey {
    Number(f64),
    Text(String),
    /// An empty cell ("-", "--"): last whichever the order.
    Missing,
}

impl SortKey {
    fn compare(&self, other: &SortKey) -> std::cmp::Ordering {
        match (self, other) {
            (SortKey::Number(a), SortKey::Number(b)) => a.total_cmp(b),
            (SortKey::Text(a), SortKey::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
            (SortKey::Number(_), SortKey::Text(_)) => std::cmp::Ordering::Less,
            (SortKey::Text(_), SortKey::Number(_)) => std::cmp::Ordering::Greater,
            (SortKey::Missing, SortKey::Missing) => std::cmp::Ordering::Equal,
            (SortKey::Missing, _) => std::cmp::Ordering::Greater,
            (_, SortKey::Missing) => std::cmp::Ordering::Less,
        }
    }
}

/// Not in the mod: [`select_table`] whose headers sort the rows, as the main screen's table: a
/// click sorts by the column (texts from A, numbers from the biggest), another one turns the
/// order round. `keys` has a value per cell; `selected` stays the row's index in `rows`.
#[allow(clippy::too_many_arguments)]
pub fn sorted_select_table(ui: &mut egui::Ui, files: &GameFiles, id: &str, columns: &[(String, f32)], rows: &[Vec<Cell>], keys: &[Vec<SortKey>], sort: &mut Option<(usize, bool)>, selected: &mut Option<usize>, height: f32) {
    select_table_sorting(ui, files, id, columns, rows, Some((keys, sort)), selected, height);
}

#[allow(clippy::too_many_arguments)]
fn select_table_sorting(ui: &mut egui::Ui, files: &GameFiles, id: &str, columns: &[(String, f32)], rows: &[Vec<Cell>], sorting: Option<(&[Vec<SortKey>], &mut Option<(usize, bool)>)>, selected: &mut Option<usize>, height: f32) {
    // not in the mod: a table out of a block has a border of its own, inside the height given
    if !in_block() {
        table_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            inside_block(|| select_table_sorting(ui, files, id, columns, rows, sorting, selected, height - 14.0));
        });
        return;
    }
    let mut sorting = sorting;
    let width = ui.available_width();
    // the rows leave the scroll bar its lane when they scroll
    let lane = if rows.len() as f32 * 22.0 > (height - 24.0).max(40.0) { ui.spacing().scroll.allocated_width() } else { 0.0 };
    let total: f32 = columns.iter().map(|c| c.1).sum();
    let widths: Vec<f32> = columns.iter().map(|c| c.1 * (width - lane) / total).collect();
    let (header, _) = ui.allocate_exact_size(vec2(width, 24.0), egui::Sense::hover());
    ui.painter().rect_filled(header, 6.0, theme::HEADER);
    let mut x = header.left();
    for (j, (title, w)) in columns.iter().map(|c| &c.0).zip(&widths).enumerate() {
        let cell = egui::Rect::from_min_size(pos2(x, header.top()), vec2(*w, header.height()));
        x += w;
        let mut arrow = None;
        if let Some((keys, sort)) = sorting.as_mut() {
            let response = ui.interact(cell, egui::Id::unique((id, "sort", j)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            if response.hovered() {
                ui.painter().rect_filled(cell.shrink(1.0), 4.0, theme::HOVER);
            }
            if response.clicked() && rows.len() > 1 {
                let numbers = keys.iter().filter_map(|k| k.get(j)).any(|k| matches!(k, SortKey::Number(_)));
                **sort = match **sort {
                    Some((c, descending)) if c == j => Some((c, !descending)),
                    _ => Some((j, numbers)),
                };
            }
            arrow = sort.filter(|&(c, _)| c == j).map(|(_, descending)| descending);
        }
        let painter = ui.painter().with_clip_rect(cell);
        let text = painter.text(pos2(cell.left() + 6.0, cell.center().y), egui::Align2::LEFT_CENTER, title, theme::bold(11.0), GOLD);
        if let Some(descending) = arrow {
            sort_arrow(&painter, pos2((text.right() + 8.0).min(cell.right() - 5.0), cell.center().y), descending);
        }
    }
    if selected.is_some_and(|i| i >= rows.len()) {
        *selected = None;
    }
    // the rows' order: as given, or by the column picked (stable: equal rows keep their order)
    let mut order: Vec<usize> = (0..rows.len()).collect();
    if let Some((keys, sort)) = &sorting
        && let Some((c, descending)) = **sort
    {
        order.sort_by(|&a, &b| match (keys.get(a).and_then(|k| k.get(c)), keys.get(b).and_then(|k| k.get(c))) {
            (Some(x), Some(y)) => compare_keys(x, y, descending),
            _ => std::cmp::Ordering::Equal,
        });
    }
    ui.allocate_ui(vec2(width, (height - 24.0).max(40.0)), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show_rows(ui, 22.0, rows.len(), |ui, range| {
            for k in range {
                let i = order[k];
                let row = &rows[i];
                let (rect, response) = ui.allocate_exact_size(vec2(width - lane, 22.0), egui::Sense::click());
                let base = if k % 2 == 1 { theme::ROW_ALT } else { theme::PANEL };
                let fill = if *selected == Some(i) {
                    theme::SELECTION
                } else if response.hovered() {
                    theme::HOVER
                } else {
                    base
                };
                ui.painter().rect_filled(rect, 3.0, fill);
                if response.clicked() {
                    *selected = Some(i);
                }
                let mut x = rect.left();
                for (cell, w) in row.iter().zip(&widths) {
                    let area = egui::Rect::from_min_size(pos2(x, rect.top()), vec2(*w, rect.height()));
                    x += w;
                    let mut left = area.left() + 6.0;
                    if let Some(country) = cell.flag {
                        let r = egui::Rect::from_center_size(pos2(left + 8.0, area.center().y), vec2(16.0, 16.0));
                        widgets::paint_jar_image(ui, files, &format!("aflags/{country}.png"), r);
                        left += 21.0;
                    }
                    let font = if cell.bold { theme::bold(12.0) } else { theme::regular(12.0) };
                    let color = cell.color.unwrap_or(theme::TEXT);
                    let mut job = egui::text::LayoutJob::simple_singleline(cell.text.clone(), font, color);
                    job.wrap = egui::text::TextWrapping::truncate_at_width((area.right() - left - 4.0).max(8.0));
                    let galley = ui.painter().layout_job(job);
                    let x = if cell.right { area.right() - 6.0 - galley.size().x } else { left };
                    ui.painter().galley(pos2(x, area.center().y - galley.size().y / 2.0), galley, color);
                }
            }
        });
    });
}

/// A choice among options (`showInputDialog` with a list, `showOptionDialog`).
#[derive(Clone, Debug)]
pub struct Choice {
    pub title: String,
    pub text: String,
    pub options: Vec<String>,
}

/// The choice over a mod window: one button per option and "Cancelar". The option picked, once
/// clicked; the choice is gone then (also on cancel).
pub fn choice_overlay(ctx: &egui::Context, t: &Translator, id: &str, choice: &mut Option<Choice>) -> Option<usize> {
    let c = choice.as_ref()?;
    let mut picked = None;
    let mut cancel = false;
    let screen = ctx.content_rect();
    // a click outside cancels, as Esc does
    let outside = egui::Area::new(egui::Id::unique((id, "choice-backdrop"))).order(egui::Order::Tooltip).fixed_pos(screen.min).interactable(true).show(ctx, |ui| {
        let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
        ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha(90));
        response.clicked()
    });
    egui::Area::new(egui::Id::unique((id, "choice"))).order(egui::Order::Tooltip).anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
        egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16).show(ui, |ui| {
            ui.set_width(480.0);
            ui.label(egui::RichText::new(&c.title).font(theme::bold(14.0)).color(theme::ACCENT));
            ui.add_space(6.0);
            for line in c.text.lines() {
                ui.add(egui::Label::new(egui::RichText::new(line).font(theme::regular(13.0))).wrap());
            }
            ui.add_space(10.0);
            for (i, option) in c.options.iter().enumerate() {
                if crate::screens::controls::wide_button(ui, option, crate::screens::controls::Kind::Secondary, true).clicked() {
                    picked = Some(i);
                }
                ui.add_space(4.0);
            }
            ui.add_space(6.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::screens::controls::button(ui, &t.text("dialog-cancel", None), crate::screens::controls::Kind::Secondary, true).clicked() {
                    cancel = true;
                }
            });
        });
    });
    if outside.inner || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        cancel = true;
    }
    if picked.is_some() || cancel {
        *choice = None;
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::{SortKey, sort_key};

    fn n(text: &str) -> f64 {
        match sort_key(text) {
            SortKey::Number(v) => v,
            other => panic!("{text}: {other:?}"),
        }
    }

    #[test]
    fn the_cells_sort_by_what_they_read() {
        assert_eq!(n("1 milhão 172 mil"), 1_172_000.0);
        assert_eq!(n("1,2 mi"), 1_200_000.0);
        assert_eq!(n("555 mil"), 555_000.0);
        assert_eq!(n("1.1M"), 1_100_000.0);
        assert_eq!(n("17.826"), 17_826.0);
        assert_eq!(n("85%"), 85.0);
        assert_eq!(n("3º"), 3.0);
        assert_eq!(n("5 / 20"), 5.0);
        assert_eq!(n("★★★☆☆"), 3.0);
        assert_eq!(n("– 35 mi"), -35_000_000.0);
        assert_eq!(n("~ 660 mi"), 660_000_000.0);
        assert_eq!(n("R$ 20,0 mi"), 20_000_000.0);
        assert!(n("29/03/2026") > n("04/03/2026"));
        assert!(n("01/01/2027") > n("31/12/2026"));
        assert!(matches!(sort_key("Nível 2"), SortKey::Text(_)));
        assert!(matches!(sort_key("Fabricio Hermes"), SortKey::Text(_)));
        assert!(matches!(sort_key("--"), SortKey::Missing));
    }
}
