//! What can be done with a player of the human's club: the squad's right-button menu
//! (`eg.HB`), the sell window (`a.jc`, "Vender Jogador", with auction `components.an`) and
//! squad numbering (`a.ce`).

use brasfoot_i18n::{Translator, args};
use brasfoot_model::ids::{ClubId, PlayerId};
use brasfoot_model::world::World;
use brasfoot_simulation::Sim;
use eframe::egui::{self, Stroke};

use crate::game_files::GameFiles;
use crate::glyphs;
use crate::screens::career::CareerScreen;
use crate::screens::{contract, menu, retire, widgets};
use crate::{format, motion, theme};
use crate::screens::controls;

/// The entries of `eg.HB`.
#[derive(Clone, Copy, PartialEq)]
pub enum PlayerAction {
    /// "Propor contrato" (`qS`)
    Contract,
    /// "Vender Jogador" (`qX`)
    Sell,
    /// "Retirar da venda" (`qR`, the squad panel's icon in the original)
    Unlist,
    /// "Aposentar Jogador" (`qW`)
    Retire,
    /// "Escolher número" (`ce`)
    Number,
    /// "Histórico do jogador" (`qC`)
    History,
    /// "Cancelar empréstimo" (`qG`)
    CancelLoan,
    /// "Comprar jogador" (`qF`)
    BuyLoaned,
    /// "Pôr para empréstimo" / "Não pôr para empréstimo" (`qE`)
    ToggleLoan,
    /// Not in the original: "Rescindir contrato"
    Terminate,
}

/// `qW` is only there for the players over 32.
pub fn can_retire(world: &World, p: PlayerId) -> bool {
    world.player(p).age > 32
}

/// `eg.HB`: the menu, a separator between the groups as the original has them. Returns the
/// entry clicked.
pub fn context_menu(ui: &mut egui::Ui, t: &Translator, world: &World, p: PlayerId) -> Option<PlayerAction> {
    ui.spacing_mut().item_spacing.y = 0.0;
    let x = world.player(p);
    let mut picked = None;
    // the entries greyed out are so by the player's state: nothing to explain on hover
    let mut entry = |ui: &mut egui::Ui, key: &str, action: Option<PlayerAction>, enabled: bool| {
        if widgets::menu_entry(ui, &t.text(key, None), enabled && action.is_some(), "") {
            picked = action;
            ui.close();
        }
    };
    entry(ui, "player-menu-contract", Some(PlayerAction::Contract), true);
    widgets::menu_separator(ui);
    // not in the original, where a player for sale can't be sold again: a new price, or out of
    // the sale
    entry(ui, "player-menu-sell", Some(PlayerAction::Sell), true);
    if x.listed_for_sale {
        entry(ui, "player-action-not-for-sale", Some(PlayerAction::Unlist), true);
    }
    entry(ui, "player-menu-retire", Some(PlayerAction::Retire), can_retire(world, p));
    entry(ui, "player-menu-terminate", Some(PlayerAction::Terminate), brasfoot_simulation::market::termination_allowed(world, p).is_ok());
    widgets::menu_separator(ui);
    entry(ui, "player-menu-number", Some(PlayerAction::Number), true);
    widgets::menu_separator(ui);
    entry(ui, "player-menu-history", Some(PlayerAction::History), true);
    widgets::menu_separator(ui);
    let can_buy = x.on_loan && x.club.is_some_and(|c| world.club(c).cash >= x.market_value as i64);
    entry(ui, "player-menu-cancel-loan", Some(PlayerAction::CancelLoan), x.on_loan);
    entry(ui, "player-menu-buy-loaned", Some(PlayerAction::BuyLoaned), can_buy);
    widgets::menu_separator(ui);
    let loan_key = if x.listed_for_loan { "player-menu-no-loan" } else { "player-menu-loan" };
    entry(ui, loan_key, Some(PlayerAction::ToggleLoan), !x.on_loan);
    picked
}

/// What an entry does.
pub fn apply(s: &mut CareerScreen, p: PlayerId, action: PlayerAction) {
    match action {
        PlayerAction::Contract => {
            s.contract_state = Some(contract::ContractState::new(&s.career.world, p));
            s.contract_open = true;
        }
        PlayerAction::Sell => s.sell = Some(SellState::new(&s.career.world, p)),
        PlayerAction::Unlist => unlist(&mut s.career.world, p),
        PlayerAction::Retire => s.retire = Some(retire::RetireState::new(&s.career.world, p)),
        PlayerAction::Number => {
            s.numbers = Some(NumberState::new(&s.career.world, s.club, p));
        }
        PlayerAction::History => s.open_player = Some(p),
        PlayerAction::CancelLoan => {
            let mut sim = Sim { world: &mut s.career.world, runtime: &mut s.career.runtime, hooks: &mut s.career.systems, human: None };
            sim.cancel_loan(p);
        }
        PlayerAction::BuyLoaned => {
            let club = s.club;
            let mut sim = Sim { world: &mut s.career.world, runtime: &mut s.career.runtime, hooks: &mut s.career.systems, human: None };
            sim.buy_loaned(club, p);
        }
        PlayerAction::ToggleLoan => {
            let x = s.career.world.player_mut(p);
            x.listed_for_loan = !x.listed_for_loan;
        }
        PlayerAction::Terminate => s.terminate = Some(TerminateState { player: p }),
    }
}

/// Not in the original: why the player's contract can't be ended now, for the button's tip.
pub fn termination_block(t: &Translator, world: &World, p: PlayerId) -> Option<String> {
    use brasfoot_simulation::market::{TERMINATION_SQUAD_MIN, TerminationError, termination_allowed};
    match termination_allowed(world, p) {
        Ok(_) => None,
        Err(TerminationError::OnLoan) => Some(t.text("terminate-blocked-loan", None)),
        Err(TerminationError::Squad) => Some(t.text("terminate-blocked-squad", Some(&args([("min", TERMINATION_SQUAD_MIN as i64)])))),
        Err(TerminationError::Cash) => Some(t.text("terminate-no-cash", None)),
        Err(TerminationError::NotHuman) => Some(String::new()),
    }
}

/// Not in the original: "Rescindir contrato", the wages left and where the player goes.
pub struct TerminateState {
    pub player: PlayerId,
}

pub fn terminate_window(s: &mut CareerScreen, state: &mut TerminateState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = crate::screens::modkit::window_frame();
    let p = state.player;
    let mut confirmed = false;
    motion::dialog(ctx, "terminate-contract", open, egui::vec2(470.0, 305.0), frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::CONTRACT), &t.text("terminate-title", None)) {
            *open = false;
        }
        let world = &s.career.world;
        let x = world.player(p);
        let Some(club) = x.club else {
            *open = false;
            return;
        };
        ui.label(egui::RichText::new(&x.name).font(theme::bold(16.0)).color(theme::STAR));
        ui.add_space(6.0);
        ui.add(egui::Label::new(egui::RichText::new(t.text("terminate-explanation", None)).font(theme::regular(13.0)).color(theme::TEXT)).wrap());
        ui.add_space(10.0);
        let cost = brasfoot_simulation::market::termination_cost(world, p);
        let cash = world.club(club).cash;
        let rows = [
            ("terminate-label-until", format::date(t, &s.career.runtime.clock, x.contract_until), theme::TEXT),
            ("terminate-label-cost", format::money(t, cost), theme::WARN),
            ("terminate-label-cash", format::money(t, cash), if cash >= cost { theme::GOOD } else { theme::BAD }),
        ];
        egui::Frame::new().fill(theme::CARD).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(10).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            egui::Grid::new("terminate-rows").num_columns(2).spacing(egui::vec2(16.0, 6.0)).show(ui, |ui| {
                for (key, value, color) in rows {
                    ui.label(egui::RichText::new(t.text(key, None)).font(theme::regular(13.0)).color(theme::MUTED));
                    ui.label(egui::RichText::new(value).font(theme::bold(13.0)).color(color));
                    ui.end_row();
                }
            });
        });
        let block = if cash < cost { Some(t.text("terminate-no-cash", None)) } else { termination_block(t, world, p) };
        if let Some(why) = block.as_ref().filter(|w| !w.is_empty()) {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(why).font(theme::regular(12.0)).color(theme::BAD));
        }
        ui.add_space(14.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if controls::button(ui, &t.text("terminate-button", None), controls::Kind::Primary, block.is_none()).clicked() {
                confirmed = true;
                *open = false;
            }
            ui.add_space(8.0);
            if controls::button(ui, &t.text("dialog-cancel", None), controls::Kind::Secondary, true).clicked() {
                *open = false;
            }
        });
    });
    if !confirmed {
        return;
    }
    let name = s.career.world.player(p).name.clone();
    let outcome = Sim { world: &mut s.career.world, runtime: &mut s.career.runtime, hooks: &mut s.career.systems, human: None }.terminate_contract(p);
    match outcome {
        Ok(done) => {
            if s.selected_player == Some(p) {
                s.selected_player = None;
            }
            let text = match done {
                brasfoot_simulation::market::Termination::Joined(club, cost) => t.text(
                    "terminate-done-joined",
                    Some(&args([("player", name), ("club", s.career.world.club(club).name.clone()), ("cost", format::money(t, cost))])),
                ),
                brasfoot_simulation::market::Termination::Retired(cost) => t.text("terminate-done-retired", Some(&args([("player", name), ("cost", format::money(t, cost))]))),
            };
            s.status = Some((text, theme::GOOD));
        }
        Err(_) => s.status = Some((t.text("terminate-failed", None), theme::WARN)),
    }
}

/// The player leaves the sale (`qR`): no longer listed, his price back to his value.
pub fn unlist(world: &mut World, p: PlayerId) {
    let x = world.player_mut(p);
    x.listed_for_sale = false;
    x.price = x.market_value;
}

/// How an auction ended.
#[derive(Clone, Copy)]
enum Outcome {
    /// Sold, to the club for the fee.
    Sold(ClubId, i32),
    /// Not in the original: nobody paid the asked price; the best bid under it, if any.
    Unsold { asked: i32, bid: Option<(ClubId, i32)> },
}

/// `a.jc`: the asked price in thousands (`uE`), the market value to start from.
pub struct SellState {
    pub player: PlayerId,
    price: String,
    auction: bool,
    result: Option<Outcome>,
    error: bool,
}

impl SellState {
    pub fn new(world: &World, p: PlayerId) -> Self {
        SellState {
            player: p,
            price: (world.player(p).market_value / 1000).to_string(),
            auction: true,
            result: None,
            error: false,
        }
    }
}

/// `jc.Nl`: the release fee, by the days of contract left (`F.fR()`).
fn release_fee_percent(days: i32) -> i32 {
    match days {
        d if d <= 0 => 0,
        1..=30 => 12,
        31..=60 => 20,
        61..=90 => 22,
        91..=180 => 25,
        181..=722 => 30,
        _ => 35,
    }
}

pub fn sell_window(s: &mut CareerScreen, state: &mut SellState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    let mut listed = None;
    let mut run_auction = None;
    let mut sell_to = None;
    let mut take_out = false;
    let size = match state.result {
        Some(Outcome::Sold(..)) => egui::vec2(440.0, 205.0),
        // three buttons, one with the buyer's name
        Some(Outcome::Unsold { .. }) => egui::vec2(540.0, 225.0),
        None if s.career.world.player(state.player).listed_for_sale => egui::vec2(440.0, 362.0),
        None => egui::vec2(440.0, 335.0),
    };
    motion::dialog(ctx, "sell-player", open, size, frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::FOR_SALE), &t.text("sell-player-title", None)) {
            *open = false;
        }
        let world = &s.career.world;
        let x = world.player(state.player);
        ui.label(egui::RichText::new(&x.name).font(theme::bold(16.0)).color(theme::STAR));
        ui.add_space(10.0);
        match state.result {
            Some(Outcome::Sold(buyer, fee)) => {
                club_line(ui, t, files, world, buyer, "sell-player-auction-won", fee, theme::GOOD);
                ui.add_space(14.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if controls::button(ui, &t.text("awards-ceremony-button-close", None), controls::Kind::Primary, true).clicked() {
                        *open = false;
                    }
                });
                return;
            }
            Some(Outcome::Unsold { asked, bid }) => {
                // not in the original: the best bid, and the choice of what to do with the sale
                ui.label(egui::RichText::new(t.text("sell-player-unsold", Some(&args([("price", format::money(t, asked as i64).trim_end().to_owned())])))).font(theme::regular(13.0)).color(theme::WARN));
                ui.add_space(8.0);
                match bid {
                    Some((club, amount)) => club_line(ui, t, files, world, club, "sell-player-best-bid", amount, theme::TEXT),
                    None => {
                        ui.label(egui::RichText::new(t.text("sell-player-no-bid", None)).font(theme::regular(13.0)).color(theme::MUTED));
                    }
                }
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if let Some((club, amount)) = bid {
                        let text = t.text("sell-player-sell-to", Some(&args([("club", world.club(club).name.clone())])));
                        if controls::button(ui, &text, controls::Kind::Primary, true).clicked() {
                            sell_to = Some((club, amount));
                        }
                    }
                    let keep = t.text("sell-player-keep-tip", Some(&args([("price", format::money(t, asked as i64).trim_end().to_owned())])));
                    if controls::button(ui, &t.text("sell-player-keep", None), controls::Kind::Secondary, true).on_hover_text(keep).clicked() {
                        *open = false;
                    }
                    if controls::button(ui, &t.text("sell-player-take-out", None), controls::Kind::Secondary, true).on_hover_text(t.text("sell-player-take-out-tip", None)).clicked() {
                        take_out = true;
                        *open = false;
                    }
                });
                return;
            }
            None => {}
        }
        if x.listed_for_sale {
            ui.label(egui::RichText::new(t.text("sell-player-listed-now", Some(&args([("price", format::money(t, x.price as i64).trim_end().to_owned())])))).font(theme::regular(12.0)).color(theme::TEXT_BLUE));
            ui.add_space(8.0);
        }
        // Km, Kn: auction (`dE`) or fixed price (`dD`)
        let modes = [t.text("sell-player-radio-auction", None), t.text("sell-player-radio-fixed", None)];
        if ui.horizontal(|ui| {
            menu::check(ui, state.auction, true);
            ui.label(egui::RichText::new(&modes[0]).font(theme::regular(13.0)));
        }).response.interact(egui::Sense::click()).clicked() {
            state.auction = true;
        }
        if ui.horizontal(|ui| {
            menu::check(ui, !state.auction, true);
            ui.label(egui::RichText::new(&modes[1]).font(theme::regular(13.0)));
        }).response.interact(egui::Sense::click()).clicked() {
            state.auction = false;
        }
        ui.add_space(12.0);
        menu::field_label(ui, &t.text("sell-player-label-fixed-price", None));
        let edit = ui.add(egui::TextEdit::singleline(&mut state.price).desired_width(160.0).margin(egui::vec2(8.0, 6.0)));
        // jc.oK(): the price written out, or "valor inválido"
        let thousands: Option<i64> = state.price.trim().parse::<i64>().ok().filter(|v| *v >= 0);
        let shown = match thousands {
            Some(v) => format::money(t, v * 1000),
            None => t.text("sell-player-invalid-value", None),
        };
        ui.label(egui::RichText::new(shown).font(theme::bold(13.0)).color(if thousands.is_some() { theme::TEXT } else { theme::TEXT_RED }));
        let _ = edit;
        ui.add_space(12.0);
        let days = brasfoot_model::player::days_between(world.today_millis(), x.contract_until);
        ui.label(egui::RichText::new(t.text("sell-player-note-contract-fee", None)).font(theme::regular(12.0)).color(theme::MUTED));
        ui.label(egui::RichText::new(t.text("sell-player-note-estimated-fee", Some(&args([("percent", release_fee_percent(days))])))).font(theme::regular(12.0)).color(theme::MUTED));
        if state.error {
            ui.add_space(6.0);
            menu::error(ui, &t.text("sell-player-error-invalid-price", None));
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if controls::button(ui, &t.text("sell-player-button-fix-price", None), controls::Kind::Primary, true).clicked() {
                match thousands.and_then(|v| i32::try_from(v * 1000).ok()) {
                    Some(price) if state.auction => run_auction = Some(price),
                    Some(price) => {
                        listed = Some(price);
                        *open = false;
                    }
                    None => state.error = true,
                }
            }
            if controls::button(ui, &t.text("sell-player-button-cancel", None), controls::Kind::Secondary, true).clicked() {
                *open = false;
            }
        });
    });
    if let Some(price) = run_auction {
        let mut sim = Sim { world: &mut s.career.world, runtime: &mut s.career.runtime, hooks: &mut s.career.systems, human: None };
        state.result = Some(match sim.auction_player(state.player, price) {
            Some((club, fee)) => {
                s.selected_player = None;
                Outcome::Sold(club, fee)
            }
            None => Outcome::Unsold { asked: price, bid: sim.best_bid(state.player, price) },
        });
    }
    if let Some((club, fee)) = sell_to {
        let mut sim = Sim { world: &mut s.career.world, runtime: &mut s.career.runtime, hooks: &mut s.career.systems, human: None };
        sim.transfer(state.player, club, fee);
        s.selected_player = None;
        state.result = Some(Outcome::Sold(club, fee));
    }
    if take_out {
        unlist(&mut s.career.world, state.player);
    }
    // jc.dD(): for sale (c(true)) at the asked price (ag(int))
    if let Some(price) = listed {
        let x = s.career.world.player_mut(state.player);
        x.listed_for_sale = true;
        x.price = price;
    }
}

/// A club's crest and a line about it and an amount, in a card.
#[allow(clippy::too_many_arguments)]
fn club_line(ui: &mut egui::Ui, t: &Translator, files: &GameFiles, world: &World, club: ClubId, key: &str, amount: i32, color: egui::Color32) {
    egui::Frame::new().fill(theme::CARD).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(8).inner_margin(12).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            widgets::crest(ui, files, world, club, 32.0);
            ui.add_space(8.0);
            let text = t.text(key, Some(&args([("club", world.club(club).name.clone()), ("price", format::money(t, amount as i64).trim_end().to_owned())])));
            ui.add(egui::Label::new(egui::RichText::new(text).font(theme::bold(14.0)).color(color)).wrap());
        });
    });
}

/// `a.ce`: squad numbering ("Numeração do elenco").
pub struct NumberState {
    pub club: ClubId,
    pub selected: Option<PlayerId>,
    number: i32,
    error: Option<&'static str>,
}

impl NumberState {
    pub fn new(world: &World, club: ClubId, player: PlayerId) -> Self {
        let number = first_free_number(world, club);
        NumberState { club, selected: Some(player), number, error: None }
    }
}

/// `ce.oz()`: smallest number in `1..=99` not yet used by the squad.
fn first_free_number(world: &World, club: ClubId) -> i32 {
    let squad = &world.club(club).squad;
    for n in 1..=99 {
        if !squad.iter().any(|&p| world.player(p).shirt_number == n) {
            return n;
        }
    }
    1
}

/// `ce.nz()`: automatic shirt numbering by position.
fn auto_number(world: &mut World, club: ClubId) {
    let squad = world.club(club).squad.clone();
    for &p in &squad {
        world.player_mut(p).shirt_number = 0;
    }
    const PRESETS: [&[i32]; 6] = [
        &[1, 12, 22],
        &[2, 6, 13, 16],
        &[3, 4, 14, 15],
        &[7, 10, 19, 20],
        &[9, 11, 21, 23],
        &[5, 8, 17, 18],
    ];
    let mut used = [0usize; 6];
    for &p in &squad {
        let pl = world.player(p);
        let mut idx = pl.position.clamp(0, 4) as usize;
        if idx == 3 && pl.side == 0 {
            idx = 5;
        }
        if used[idx] < PRESETS[idx].len() {
            let num = PRESETS[idx][used[idx]];
            used[idx] += 1;
            world.player_mut(p).shirt_number = num;
        }
    }
    for &p in &squad {
        if world.player(p).shirt_number <= 0 {
            let free = first_free_number(world, club);
            world.player_mut(p).shirt_number = free;
        }
    }
}

pub fn number_window(s: &mut CareerScreen, state: &mut NumberState, ctx: &egui::Context, t: &Translator, files: &GameFiles, open: &mut bool) {
    let frame = egui::Frame::new().fill(theme::PANEL).stroke(Stroke::new(1.0, theme::BORDER)).corner_radius(12).inner_margin(16);
    motion::dialog(ctx, "squad-numbers", open, egui::vec2(540.0, 460.0), frame, |ui, open| {
        if widgets::dialog_title(ui, files, Some(glyphs::USERS), &t.text("squad-numbers-title", None)) {
            *open = false;
        }
        ui.add_space(6.0);
        let squad = {
            let mut list = s.career.world.club(state.club).squad.clone();
            list.sort_by(|&a, &b| {
                let pa = s.career.world.player(a);
                let pb = s.career.world.player(b);
                pa.position.cmp(&pb.position).then_with(|| pa.name.cmp(&pb.name))
            });
            list
        };
        ui.columns(2, |cols| {
            cols[0].label(egui::RichText::new(t.text("squad-numbers-select", None)).font(theme::bold(12.0)));
            cols[0].add_space(4.0);
            egui::ScrollArea::vertical().auto_shrink([false, true]).id_salt("squad-numbers-list").max_height(300.0).show(&mut cols[0], |ui| {
                for &p in &squad {
                    let pl = s.career.world.player(p);
                    let selected = state.selected == Some(p);
                    let label = if pl.shirt_number > 0 {
                        format!("#{}  {}", pl.shirt_number, pl.name)
                    } else {
                        pl.name.clone()
                    };
                    if ui.selectable_label(selected, label).clicked() {
                        state.selected = Some(p);
                        state.error = None;
                    }
                }
            });
            cols[0].add_space(8.0);
            cols[0].horizontal(|ui| {
                if controls::button(ui, &t.text("squad-numbers-auto", None), controls::Kind::Secondary, true).clicked() {
                    auto_number(&mut s.career.world, state.club);
                    state.number = first_free_number(&s.career.world, state.club);
                    state.error = None;
                }
                if controls::button(ui, &t.text("squad-numbers-clear-all", None), controls::Kind::Secondary, true).clicked() {
                    for &p in &squad {
                        s.career.world.player_mut(p).shirt_number = 0;
                    }
                    state.number = first_free_number(&s.career.world, state.club);
                    state.error = None;
                }
            });

            cols[1].add_space(20.0);
            cols[1].label(egui::RichText::new(t.text("squad-numbers-prompt", None)).font(theme::regular(12.0)));
            cols[1].add_space(8.0);
            cols[1].add(egui::DragValue::new(&mut state.number).range(1..=99).speed(0.2));
            cols[1].add_space(8.0);
            if controls::button(&mut cols[1], &t.text("squad-numbers-choose", None), controls::Kind::Primary, true).clicked() {
                if let Some(p) = state.selected {
                    let taken = squad.iter().any(|&other| s.career.world.player(other).shirt_number == state.number);
                    if taken {
                        state.error = Some("squad-numbers-taken");
                    } else {
                        s.career.world.player_mut(p).shirt_number = state.number;
                        state.number = first_free_number(&s.career.world, state.club);
                        state.error = None;
                    }
                } else {
                    state.error = Some("squad-numbers-none-selected");
                }
            }
            if let Some(err) = state.error {
                cols[1].add_space(8.0);
                menu::error(&mut cols[1], &t.text(err, None));
            }
            cols[1].add_space(24.0);
            if controls::button(&mut cols[1], &t.text("squad-numbers-clear-selected", None), controls::Kind::Secondary, state.selected.is_some()).clicked() {
                if let Some(p) = state.selected {
                    s.career.world.player_mut(p).shirt_number = 0;
                    state.number = first_free_number(&s.career.world, state.club);
                    state.error = None;
                }
            }
        });
    });
}
