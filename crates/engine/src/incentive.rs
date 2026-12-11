//! Not in the original: the bonus ("bicho") the human club promises its players for winning. It
//! stands for every match of the club until changed. In each match they play a little above
//! themselves and tire a little more; the club pays it only when they win, a share of the
//! squad's monthly wages. No bonus repeats in two matches in a row: after one, the next match
//! takes only a lower one, and the match after that is free again ([`cap`]).

use brasfoot_model::ids::{ClubId, MatchId, PlayerId};
use brasfoot_model::mods::Incentive;
use brasfoot_model::world::World;

/// The levels: none, normal, double and triple.
pub const LEVELS: usize = 4;
/// What the players gain of their value in the match, by level.
pub const BOOST: [f64; LEVELS] = [0.0, 0.03, 0.06, 0.10];
/// What a win costs, by level: a share of the squad's monthly wages.
pub const COST: [f64; LEVELS] = [0.0, 0.20, 0.40, 0.75];
/// How much more the players tire in the match, by level.
pub const TIRING: [f64; LEVELS] = [0.0, 0.012, 0.024, 0.04];

/// The promise in force for `club`, if the club is still the human's.
fn promise_of(world: &World, club: ClubId) -> Option<&Incentive> {
    world.mods.incentive.as_ref().filter(|i| i.club == club && world.club(club).human)
}

/// The level promised to `club`, 0 for none.
pub fn level(world: &World, club: ClubId) -> usize {
    promise_of(world, club).map_or(0, |i| i.level.min(LEVELS - 1))
}

/// What the players of `p`'s club gain in `m`: 1 without a bonus, or when the club with the
/// promise is not one of the sides (a national team's match).
pub fn boost(world: &World, m: MatchId, p: PlayerId) -> f64 {
    let Some(club) = world.player(p).club else { return 1.0 };
    let g = world.game_match(m);
    if g.home != Some(club) && g.away != Some(club) {
        return 1.0;
    }
    1.0 + BOOST[level(world, club)]
}

/// What `club`'s players tire more in its matches by the bonus promised: 1 for none.
pub fn tiring(world: &World, club: ClubId) -> f64 {
    1.0 + TIRING[level(world, club)]
}

/// The highest level `club` may promise for its next match: one under the last match's bonus,
/// unless that one was itself under a cap (or none), when every level is free.
pub fn cap(world: &World, club: ClubId) -> usize {
    match world.mods.incentive_last.as_ref().filter(|l| l.club == club) {
        Some(l) if !l.capped && l.level > 0 => l.level - 1,
        _ => LEVELS - 1,
    }
}

/// What a win at `level` costs `club` now.
pub fn cost(world: &World, club: ClubId, level: usize) -> i64 {
    let wages: i64 = world.club(club).squad.iter().map(|&p| world.player(p).salary.max(0) as i64).sum();
    (wages as f64 * COST[level.min(LEVELS - 1)]).round() as i64
}

/// Promises `level` (0 takes the promise back) to `club`, for its matches from now on, up to
/// what the last match lets ([`cap`]).
pub fn promise(world: &mut World, club: ClubId, level: usize) {
    let level = level.min(cap(world, club));
    world.mods.incentive = (level > 0).then(|| Incentive { club, level });
}

/// After a match of the human club: keeps its bonus for the next one's cap, and lowers the
/// promise standing to what the next match lets.
fn remember(world: &mut World, m: MatchId) {
    let g = world.game_match(m);
    let Some(club) = [g.home, g.away].into_iter().flatten().find(|&c| world.club(c).human && !crate::clubs::is_national_team(world, c)) else { return };
    let capped = cap(world, club) < LEVELS - 1;
    let level = level(world, club);
    world.mods.incentive_last = Some(brasfoot_model::mods::IncentiveLast { club, level, capped });
    let next = cap(world, club);
    if let Some(i) = world.mods.incentive.as_mut().filter(|i| i.club == club && i.level > next) {
        i.level = next;
    }
    if world.mods.incentive.as_ref().is_some_and(|i| i.level == 0) {
        world.mods.incentive = None;
    }
}

/// After `m`: the bonus is paid when the club with the promise played it and won (its goals,
/// or the shoot-out). The promise stands. The amount paid, 0 for none.
pub fn settle(world: &mut World, m: MatchId) -> i64 {
    let paid = pay(world, m);
    remember(world, m);
    paid
}

fn pay(world: &mut World, m: MatchId) -> i64 {
    let g = world.game_match(m);
    let Some(i) = [g.home, g.away].into_iter().flatten().find_map(|c| promise_of(world, c)).cloned() else { return 0 };
    let g = world.game_match(m);
    let home = g.home == Some(i.club);
    let (mine, theirs) = if home { (g.home_goals, g.away_goals) } else { (g.away_goals, g.home_goals) };
    let won = mine > theirs || mine == theirs && g.winner == Some(i.club);
    if !won {
        return 0;
    }
    let amount = cost(world, i.club, i.level).min(i32::MAX as i64);
    world.club_payment(i.club, amount as i32, 0);
    amount
}
