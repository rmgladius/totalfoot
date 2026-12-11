//! Not in the original: the automatic coach of this copy of the game. Before a match it picks
//! the human club's formation, eleven, bench and tactic against the rival; during the match it
//! weighs substitutions and tactics with the score and the time left. It reads everything from
//! the mod's tactics forecast (`tactics::goals`), the same the smart AI plays by, and draws no
//! random numbers, so the simulation's sequence is the same with it on or off.

use std::cmp::Ordering;

use brasfoot_model::ids::{ClubId, MatchId, PlayerId};
use brasfoot_model::world::World;

use crate::tables::{FORMATIONS, SLOT_ROLE};
use crate::tactics::{self, Lineup, TacticsMatch};
use crate::value::{FRESH, fitness_factor, match_value, mod_value};

/// Energy under which the coach takes a player off at any minute, for a reserve of about his
/// level with the energy each has (`value::fitness_factor`).
pub const TIRED_OUT: i32 = 60;
/// "About his level": at most this many value points (`Motor.valor`) less in the place.
const SIMILAR: f64 = 3.0;
/// A match this sure either way (chance of the result) is decided: the coach rests whoever
/// is under [`FRESH`] for a reserve up to [`SPARE_GAP`] points weaker, for the next matches.
const DECIDED: f64 = 0.95;
const SPARE_GAP: f64 = 12.0;
/// Times a player has tired on average through a match (`simulate::tire_players`, every seven
/// minutes of each half, about fifteen in all; the keeper only after the break).
const AVERAGE_TIRINGS: i32 = 7;
const KEEPER_AVERAGE_TIRINGS: i32 = 4;
/// The bench: a keeper, two centre backs, a full back of each side, a defensive midfielder,
/// two midfielders, two forwards and a winger, each the best left for that place.
const BENCH: [i32; 11] = [1, 4, 6, 2, 9, 12, 15, 14, 20, 21, 18];
/// Expected points a change must add to be suggested.
const MIN_GAIN: f64 = 0.03;
/// What taking off an injured player is worth besides the forecast: he plays on at full
/// strength in this game, so he leaves only for someone about as good.
const INJURED_BONUS: f64 = 0.05;
/// What resting a tired player is worth: enough to bring on a reserve a little weaker.
const TIRED_BONUS: f64 = 0.1;
/// The most changes suggested at once.
const MAX_CHANGES: i32 = 3;
/// Under this energy a player is spared whenever a fresh one of his position can play: with
/// 70 he ends a match at about 30.
pub const REST_BELOW: i32 = 70;
/// From here down to [`REST_BELOW`] a player gives way to a reserve of about his level: up to
/// [`SOFT_LOSS`] value points a point of energy under it, three at 70.
const SOFT_BELOW: i32 = 80;
const SOFT_LOSS: f64 = 0.3;
/// How much lower the chance of winning the next match of the competition must be for a
/// player one yellow from a ban to be spared now, for it.
const HARDER: f64 = 0.05;
/// The minutes of the second half when the automatic coach weighs every change.
pub const SUBSTITUTION_MINUTES: [i32; 2] = [60, 75];
/// Until this minute the automatic coach keeps a substitution for an injury.
pub const SPARE_UNTIL: i32 = 80;
/// After this minute a tired player plays to the end: going off would rest him for nothing.
pub const LAST_REST: i32 = 85;
/// Engine ticks of a match played on the round screen: about 48 a half with the added time.
const MATCH_TICKS: f64 = 96.0;
/// The minutes (engine ticks) when the coach looks at the score again during the match.
pub const CHECKPOINTS: [i32; 3] = [46, 61, 76];

/// Chances of the final result for the coached side.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Forecast {
    pub win: f64,
    pub draw: f64,
    pub loss: f64,
}

impl Forecast {
    pub fn points(&self) -> f64 {
        3.0 * self.win + self.draw
    }
}

/// What the coach picked for a match.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// The index in `FORMATIONS` (1 to 12).
    pub formation: usize,
    /// The eleven and their places, in the formation's order.
    pub eleven: Vec<(PlayerId, i32)>,
    pub bench: Vec<PlayerId>,
    /// Style, marking and where to attack.
    pub tactic: [i32; 3],
    /// What the rival is expected to play.
    pub rival_tactic: [i32; 3],
    pub forecast: Forecast,
    /// Who the coach spared and left out of the eleven, and why.
    pub spared: Vec<(PlayerId, Spared)>,
}

/// Why the coach spared a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spared {
    /// Under [`REST_BELOW`] of energy.
    Tired,
    /// One yellow from a ban, with a harder match of the competition next.
    Booked,
}

/// Why a substitution is suggested.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Injured,
    /// The goal has no keeper (he was sent off).
    Keeper,
    /// On a yellow card: a second one leaves the side with ten.
    Booked,
    /// Under [`TIRED_OUT`], for someone of about his level.
    Tired,
    /// Better in the same place.
    Stronger,
    /// A player of a line further forward.
    MoreAttack,
    MoreDefence,
}

/// A substitution the coach suggests.
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub leaving: PlayerId,
    pub coming: PlayerId,
    /// The place the player coming on takes: the leaving player's or a free one of his line.
    pub slot: i32,
    pub reason: Reason,
    pub before: Forecast,
    pub after: Forecast,
}

/// A tactic the coach suggests during the match.
#[derive(Clone, Debug, PartialEq)]
pub struct TacticChange {
    pub tactic: [i32; 3],
    pub before: Forecast,
    pub after: Forecast,
}

/// A side's match as the coach reads it during play.
#[derive(Clone, Debug, Default)]
pub struct InPlay {
    pub clubs: [Option<ClubId>; 2],
    /// The coached side, 0 at home.
    pub side: usize,
    /// Both sides on the pitch now, with their places.
    pub pitch: [Vec<(PlayerId, i32)>; 2],
    pub bench: Vec<PlayerId>,
    /// Both sides' style, marking and where they attack.
    pub tactics: [[i32; 3]; 2],
    /// Goals of the coached side and of the rival.
    pub score: [i32; 2],
    /// Share of the match still to play, 0 to 1.
    pub remaining: f64,
    pub substitutions_left: i32,
    /// Players of the coached side on the pitch with a yellow card, and injured.
    pub booked: Vec<PlayerId>,
    pub injured: Vec<PlayerId>,
}

/// What the coach looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Every change that adds to the forecast.
    Everything,
    /// Only a player injured, a tired one in his own place, or a goal without its keeper.
    Urgent,
}

/// A side of a match being played, as the coach reads it: who is on the pitch and where, the
/// bench, both tactics, the score, the cards and the injuries so far.
pub fn read_match(world: &World, m: MatchId, side: usize, half: i32, minute: i32) -> InPlay {
    let g = world.game_match(m);
    let clubs = [g.home, g.away];
    let on_pitch = |list: &[PlayerId]| -> Vec<(PlayerId, i32)> { list.iter().map(|&p| (p, world.player(p).slot)).filter(|&(_, slot)| (1..=25).contains(&slot)).collect() };
    let pitch = [on_pitch(&g.home_played), on_pitch(&g.away_played)];
    let playing = |p: &PlayerId| pitch[side].iter().any(|(q, _)| q == p);
    let bench = if side == 0 { &g.home_bench } else { &g.away_bench };
    let with = |kind: i32| -> Vec<PlayerId> { g.events.iter().filter(|e| e.kind == kind && e.club == clubs[side]).filter_map(|e| e.player).filter(playing).collect() };
    let tactic = |club: Option<ClubId>| [tactics::club_style(world, club), tactics::club_marking(world, club), tactics::club_wings(world, club)];
    let goals = [g.home_goals, g.away_goals];
    InPlay {
        clubs,
        side,
        bench: bench.iter().copied().filter(|p| !playing(p)).collect(),
        tactics: [tactic(clubs[0]), tactic(clubs[1])],
        score: [goals[side], goals[1 - side]],
        remaining: remaining_share(half, minute),
        substitutions_left: g.substitutions_left.get(side).copied().unwrap_or(0),
        booked: with(crate::simulate::event_kind::YELLOW),
        injured: with(crate::simulate::event_kind::INJURY),
        pitch,
    }
}

/// The share of the match still to play at a minute of the round screen (a half runs to
/// about 48; half time is the second half's minute 0).
pub fn remaining_share(half: i32, minute: i32) -> f64 {
    let played = if half <= 1 { minute } else { 48 + minute };
    ((MATCH_TICKS - played as f64) / MATCH_TICKS).clamp(0.0, 1.0)
}

fn poisson(l: f64, k: i32) -> f64 {
    let mut q = (-l).exp();
    for i in 1..=k {
        q *= l / i as f64;
    }
    q
}

/// The chances of the final result of `side` with both tactics fixed in `p`, from the score
/// now and the goals each side is expected to score in the time left.
pub fn forecast(world: &World, p: &TacticsMatch, side: usize, score: [i32; 2], remaining: f64) -> Forecast {
    let mine = tactics::goals(world, p, side) * remaining;
    let theirs = tactics::goals(world, p, 1 - side) * remaining;
    let lead = score[0] - score[1];
    let (mut win, mut draw, mut total) = (0.0, 0.0, 0.0);
    for i in 0..=10 {
        for j in 0..=10 {
            let q = poisson(mine, i) * poisson(theirs, j);
            total += q;
            match (lead + i - j).cmp(&0) {
                Ordering::Greater => win += q,
                Ordering::Equal => draw += q,
                Ordering::Less => {}
            }
        }
    }
    if total > 0.0 {
        win /= total;
        draw /= total;
    }
    Forecast { win, draw, loss: (1.0 - win - draw).max(0.0) }
}

fn fixed(side: usize, mine: [i32; 3], rival: [i32; 3]) -> [Option<[i32; 3]>; 2] {
    if side == 0 { [Some(mine), Some(rival)] } else { [Some(rival), Some(mine)] }
}

/// The value of a tactic: its expected points less the cards heavier marking brings
/// (`Taticas.CUSTO_CARTAO`), for the time left.
fn tactic_value(f: &Forecast, tactic: [i32; 3], remaining: f64) -> f64 {
    f.points() - tactics::CARD_COST * (tactic[1] * tactic[1]) as f64 * remaining
}

/// The tactic of `side` with the most expected points against the rival's, with the score and
/// the time left. Ties keep the first tried, balanced and light marking through the middle.
pub fn best_tactic(world: &World, base: &TacticsMatch, side: usize, rival: [i32; 3], score: [i32; 2], remaining: f64) -> ([i32; 3], Forecast) {
    let mut p = base.forecast();
    let mut best: Option<(f64, [i32; 3], Forecast)> = None;
    for style in 0..3 {
        for marking in 0..3 {
            for wings in 0..2 {
                let t = [style, marking, wings];
                p.fixed = Some(fixed(side, t, rival));
                let f = forecast(world, &p, side, score, remaining);
                let value = tactic_value(&f, t, remaining);
                if best.as_ref().is_none_or(|b| value > b.0) {
                    best = Some((value, t, f));
                }
            }
        }
    }
    let (_, t, f) = best.expect("there are tactics");
    (t, f)
}

/// How the rival picks its tactic at kick-off (`tactics::ai_pick` without the plain AI's
/// noise): a club told what to play does so, the smart AI takes its analyst's advice, the rest
/// follow the AI rules.
pub fn rival_tactic(world: &World, p: &TacticsMatch, rival_side: usize, directive: Option<[i32; 3]>) -> [i32; 3] {
    if let Some(d) = directive {
        return d;
    }
    if world.mods.smart_ai && p.matters {
        let coached = p.clubs[1 - rival_side].expect("a match has two clubs");
        return tactics::advise(world, p, rival_side, tactics::SMART_AI_ANALYST, tactics::advice_seed(world, coached)).best;
    }
    tactics::ai_choice(world, p, rival_side)
}

/// A player's worth in a place for the line-up, in tenths of a value point: the place's value
/// (`Motor.valor`) with the energy he is expected to have through the match, as he tires, less
/// a little under 80 of energy, so a reserve of about his level rests him.
fn rating(world: &World, p: PlayerId, slot: i32) -> i64 {
    let player = world.player(p);
    let average = if crate::energy::carries_over(world) {
        // energy carrying over: every seven minutes by his place, age and marking
        player.fitness - (AVERAGE_TIRINGS as f64 * crate::energy::tick_in(player, slot, crate::energy::marking(world, player.club))).round() as i32
    } else {
        let tirings = if slot == 1 { KEEPER_AVERAGE_TIRINGS } else { AVERAGE_TIRINGS };
        player.fitness - tirings * player.match_tiredness()
    };
    let value = mod_value(world.game.individual_skills, player, slot) as f64 * fitness_factor(world, average);
    let soft = (SOFT_BELOW - player.fitness).clamp(0, SOFT_BELOW - REST_BELOW) as f64 * SOFT_LOSS;
    ((value - soft) * 10.0).round() as i64
}

/// Whether a player is one yellow from a ban in a competition (`CompetitionStats::is_suspended`
/// at three).
fn one_from_ban(world: &World, p: PlayerId, competition: Option<brasfoot_model::ids::CompetitionId>) -> bool {
    world.player(p).competition_stats.iter().find(|h| h.competition_id == competition).is_some_and(|h| h.yellow_cards == 2 && h.red_cards == 0)
}

/// Whether a match is part of a knockout tie, and whether it is its first leg (the stage's
/// tie of the day, `simulate::knockout_flags`).
fn knockout_leg(world: &World, m: MatchId) -> Option<bool> {
    let stage = world.game_match(m).stage?;
    let s = world.stage(stage);
    if s.class != brasfoot_model::saved::StageKind::Knockout {
        return None;
    }
    let two_legged = s.rounds.get(s.round.max(0) as usize).is_some_and(|tie| tie.two_legged);
    Some(two_legged && s.leg == 1)
}

/// The club's next match in the same competition after `m`, as the calendar has it.
fn next_in_competition(world: &World, club: ClubId, m: MatchId) -> Option<MatchId> {
    let competition = world.game_match(m).competition?;
    let days = &world.game.days;
    let from = days.iter().position(|d| d.matches.contains(&m)).unwrap_or(world.game.day.max(0) as usize);
    days.iter().skip(from + 1).flat_map(|d| d.matches.iter().copied()).find(|&n| {
        let g = world.game_match(n);
        n != m && g.competition == Some(competition) && (g.home == Some(club) || g.away == Some(club))
    })
}

/// The club's chance of winning a match with both likely elevens and the plain tactic, for
/// comparing two matches.
fn plain_win_chance(world: &World, club: ClubId, m: MatchId) -> f64 {
    let g = world.game_match(m);
    let (Some(home), Some(away)) = (g.home, g.away) else { return 0.5 };
    let mut p = tactics::measure(world, Some(home), Some(away), tactics::likely_eleven(world, home), tactics::likely_eleven(world, away));
    p.fixed = Some([Some([0, 0, 0]), Some([0, 0, 0])]);
    forecast(world, &p, if home == club { 0 } else { 1 }, [0, 0], 1.0).win
}

/// Whether the coach spares the players one yellow from a ban in this match, so a ban does not
/// fall on a harder one: in the first leg of a knockout tie, and when the club's next match in
/// the competition is a knockout one or harder to win. In a match that decides a tie, in the
/// last one and in a friendly, everyone plays.
pub fn spares_booked(world: &World, club: ClubId, m: MatchId) -> bool {
    let Some(competition) = world.game_match(m).competition else { return false };
    if world.competition(competition).kind == 0 {
        return false;
    }
    if let Some(first_leg) = knockout_leg(world, m) {
        return first_leg;
    }
    let Some(next) = next_in_competition(world, club, m) else { return false };
    knockout_leg(world, next).is_some() || plain_win_chance(world, club, next) < plain_win_chance(world, club, m) - HARDER
}

/// The players the coach spares in a match when someone of their position can play: under
/// [`REST_BELOW`] of energy, and one yellow from a ban when [`spares_booked`].
pub fn spared(world: &World, club: ClubId, m: MatchId, candidates: &[PlayerId]) -> Vec<PlayerId> {
    let booked = spares_booked(world, club, m);
    let competition = world.game_match(m).competition;
    candidates.iter().copied().filter(|&p| world.player(p).fitness < REST_BELOW || booked && one_from_ban(world, p, competition)).collect()
}

/// The assignment of each row to its own column with the least total cost (the Hungarian
/// method); rows must not outnumber columns. Returns each row's column.
fn assign(cost: &[Vec<i64>]) -> Vec<usize> {
    const INF: i64 = i64::MAX / 4;
    let n = cost.len();
    let m = cost.first().map_or(0, Vec::len);
    let (mut u, mut v) = (vec![0i64; n + 1], vec![0i64; m + 1]);
    // the row (from 1) holding each column (from 1), 0 for none
    let mut owner = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];
    for row in 1..=n {
        owner[0] = row;
        let mut j0 = 0;
        let mut least = vec![INF; m + 1];
        let mut used = vec![false; m + 1];
        loop {
            used[j0] = true;
            let i0 = owner[j0];
            let (mut delta, mut j1) = (INF, 0);
            for j in 1..=m {
                if !used[j] {
                    let reduced = cost[i0 - 1][j - 1] - u[i0] - v[j];
                    if reduced < least[j] {
                        least[j] = reduced;
                        way[j] = j0;
                    }
                    if least[j] < delta {
                        delta = least[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=m {
                if used[j] {
                    u[owner[j]] += delta;
                    v[j] -= delta;
                } else {
                    least[j] -= delta;
                }
            }
            j0 = j1;
            if owner[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            owner[j0] = owner[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut columns = vec![0; n];
    for j in 1..=m {
        if owner[j] != 0 {
            columns[owner[j] - 1] = j - 1;
        }
    }
    columns
}

/// The eleven of a formation with the highest total rating: every player in one place at most.
/// Places left without anyone (fewer than eleven can play) are left out. For a human team a
/// star is also worth what he adds to his line (`stars`): his weight for each place of his
/// position in the formation, himself included.
fn eleven_for(world: &World, candidates: &[PlayerId], slots: &[i32; 11], stars: bool) -> Vec<(PlayerId, i32)> {
    // empty columns fill the places nobody can take, at no cost
    let columns = candidates.len().max(slots.len());
    let line = |p: PlayerId| -> i64 {
        if !stars {
            return 0;
        }
        let player = world.player(p);
        let places = slots.iter().filter(|&&s| crate::tables::SLOT_ROLE[s as usize][0] == player.position).count() as i64;
        crate::stars::weight(player) as i64 * places * 10
    };
    let cost: Vec<Vec<i64>> = slots
        .iter()
        .map(|&slot| (0..columns).map(|k| candidates.get(k).map_or(0, |&p| -(rating(world, p, slot) + line(p)))).collect())
        .collect();
    let picked = assign(&cost);
    slots.iter().zip(picked).filter_map(|(&slot, k)| candidates.get(k).map(|&p| (p, slot))).collect()
}

fn lineup_of(list: &[(PlayerId, i32)]) -> Lineup {
    Lineup { players: list.iter().map(|&(p, _)| p).collect(), slots: Some(list.iter().copied().collect()) }
}

/// The coach's plan for `club` in `game_match`: of the twelve formations, the one whose best
/// eleven, with its best tactic against what the rival is expected to play, has the most
/// expected points against the rival's likely eleven; then the bench from who is left. Not
/// risking anyone comes first: a spared player ([`spared`]) starts only when his position has
/// not enough others for the formation, and the formation with the fewest of them wins.
pub fn plan(world: &World, club: ClubId, game_match: MatchId, candidates: &[PlayerId]) -> Option<Plan> {
    let g = world.game_match(game_match);
    let side = if g.home == Some(club) { 0 } else { 1 };
    let rival = if side == 0 { g.away } else { g.home }?;
    let theirs = tactics::likely_eleven(world, rival);
    let rival_current = [tactics::club_style(world, Some(rival)), tactics::club_marking(world, Some(rival)), tactics::club_wings(world, Some(rival))];
    let spared = spared(world, club, game_match, candidates);
    let mut best: Option<(usize, f64, Plan)> = None;
    for (formation, slots) in FORMATIONS.iter().enumerate().skip(1) {
        // the spared players of a position stay out when the others of it fill its places
        let fresh = |position: i32| candidates.iter().filter(|&&p| world.player(p).position == position && !spared.contains(&p)).count();
        let places = |position: i32| slots.iter().filter(|&&s| SLOT_ROLE[s as usize][0] == position).count();
        let pool: Vec<PlayerId> = candidates.iter().copied().filter(|p| !spared.contains(p) || fresh(world.player(*p).position) < places(world.player(*p).position)).collect();
        // a human team also tries the eleven that counts what its stars add to their lines,
        // and keeps it only when the forecast says it is better
        let plain = eleven_for(world, &pool, slots, false);
        let mut elevens = vec![plain.clone()];
        if world.club(club).human {
            let starred = eleven_for(world, &pool, slots, true);
            if starred != plain {
                elevens.push(starred);
            }
        }
        for eleven in elevens {
            let mine = lineup_of(&eleven);
            let mut p = if side == 0 {
                tactics::measure(world, Some(club), Some(rival), mine, theirs.clone())
            } else {
                tactics::measure(world, Some(rival), Some(club), theirs.clone(), mine)
            };
            // a human club's match always matters to the smart AI (tactics::matters_to_human)
            p.matters = world.mods.smart_ai;
            let rival_tactic = if world.club(rival).human { rival_current } else { rival_tactic(world, &p, 1 - side, None) };
            let (tactic, forecast) = best_tactic(world, &p, side, rival_tactic, [0, 0], 1.0);
            let value = tactic_value(&forecast, tactic, 1.0);
            let risked = eleven.iter().filter(|(p, _)| spared.contains(p)).count();
            if best.as_ref().is_none_or(|b| risked < b.0 || risked == b.0 && value > b.1) {
                best = Some((risked, value, Plan { formation, eleven, bench: Vec::new(), tactic, rival_tactic, forecast, spared: Vec::new() }));
            }
        }
    }
    let (_, _, mut plan) = best?;
    plan.spared = spared
        .iter()
        .copied()
        .filter(|p| !plan.eleven.iter().any(|(q, _)| q == p))
        .map(|p| (p, if world.player(p).fitness < REST_BELOW { Spared::Tired } else { Spared::Booked }))
        .collect();
    let mut left: Vec<PlayerId> = candidates.iter().copied().filter(|p| !plan.eleven.iter().any(|(q, _)| q == p)).collect();
    for slot in BENCH {
        // the spared ones last on the bench too
        let key = |p: PlayerId| (!spared.contains(&p), rating(world, p, slot));
        let pick = left.iter().copied().enumerate().max_by(|(i, a), (j, b)| key(*a).cmp(&key(*b)).then(j.cmp(i)));
        if let Some((i, p)) = pick {
            plan.bench.push(p);
            left.remove(i);
        }
    }
    Some(plan)
}

/// The match in `s` with the coached side's players in `mine`, both tactics as they are.
fn measure_in_play(world: &World, s: &InPlay, mine: &[(PlayerId, i32)], tactic: [i32; 3]) -> TacticsMatch {
    let (home, away) = if s.side == 0 { (lineup_of(mine), lineup_of(&s.pitch[1])) } else { (lineup_of(&s.pitch[0]), lineup_of(mine)) };
    let mut p = tactics::measure(world, s.clubs[0], s.clubs[1], home, away);
    p.fixed = Some(fixed(s.side, tactic, s.tactics[1 - s.side]));
    p
}

fn evaluate(world: &World, s: &InPlay, mine: &[(PlayerId, i32)]) -> Forecast {
    let p = measure_in_play(world, s, mine, s.tactics[s.side]);
    forecast(world, &p, s.side, s.score, s.remaining)
}

/// The line of a place: 0 the keeper, 1 the defence (2 to 9), 2 the midfield (10 to 17), 3 the
/// attack.
/// Not in the original: the players in the centre backs' places (3 to 8), as the engine counts
/// them for a human side.
fn centre_backs(list: &[(PlayerId, i32)]) -> usize {
    list.iter().filter(|&&(_, slot)| (3..=8).contains(&slot)).count()
}

fn line(slot: i32) -> i32 {
    match slot {
        ..=1 => 0,
        2..=9 => 1,
        10..=17 => 2,
        _ => 3,
    }
}

/// Where `coming` may play instead of the player at `index`: a keeper only in goal, the others
/// in the leaving player's place or, when he plays another position, in the free place of his
/// own position where he is worth the most.
fn places_for(world: &World, mine: &[(PlayerId, i32)], index: usize, coming: PlayerId) -> Vec<i32> {
    let (leaving, slot) = mine[index];
    let player = world.player(coming);
    let keeper_free = !mine.iter().enumerate().any(|(i, &(_, s))| i != index && s == 1);
    if player.position == 0 {
        return if slot == 1 || keeper_free { vec![1] } else { Vec::new() };
    }
    if slot == 1 {
        return Vec::new();
    }
    let mut places = vec![slot];
    if player.position != world.player(leaving).position {
        let taken = |s: i32| mine.iter().enumerate().any(|(i, &(_, t))| i != index && t == s);
        let fits = |s: i32| SLOT_ROLE[s as usize][0] == player.position || player.position == 1 && (s == 10 || s == 17);
        let individual = world.game.individual_skills;
        let free = (2..=25).filter(|&s| s != slot && !taken(s) && fits(s)).max_by(|&a, &b| mod_value(individual, player, a).cmp(&mod_value(individual, player, b)).then(b.cmp(&a)));
        places.extend(free);
    }
    places
}

/// Per minute the engine books someone about once in 35 draws late in a half, more with light
/// marking (`simulate::incidents`); one side in two, about one player in ten of it.
fn second_yellow_chance(s: &InPlay) -> f64 {
    let marking_bonus = [30.0, 10.0, 0.0];
    let marking = s.tactics[s.side][1].clamp(0, 2) as usize;
    let minutes = s.remaining * 90.0;
    (minutes * 0.5 / (35.0 + marking_bonus[marking]) / 10.0).min(1.0)
}

/// Up to `max` substitutions (three at most), the best first, each one with the earlier ones
/// made. A change is made when the forecast gains, counting an injury, the risk of a second
/// yellow and a tired player (under [`TIRED_OUT`]) going off for a fresh one of about his level;
/// with the match decided, anyone under [`FRESH`] for a fresh one a little weaker.
pub fn suggest_changes(world: &World, s: &InPlay, look: Look, max: i32) -> Vec<Change> {
    let tired = |p: PlayerId| world.player(p).fitness < TIRED_OUT;
    let keeper_missing = |list: &[(PlayerId, i32)]| !list.iter().any(|&(_, slot)| slot == 1);
    let mut mine = s.pitch[s.side].clone();
    if look == Look::Urgent && !keeper_missing(&mine) && !mine.iter().any(|&(p, _)| s.injured.contains(&p) || tired(p)) {
        return Vec::new();
    }
    let mut bench = s.bench.clone();
    let mut before = evaluate(world, s, &mine);
    // the side's value points on the pitch, with what the stars add to their lines when it is
    // a human team (`stars`)
    let stars = s.clubs[s.side].is_some_and(|c| world.club(c).human);
    let total = |list: &[(PlayerId, i32)]| -> f64 {
        let ids: Vec<PlayerId> = list.iter().map(|&(p, _)| p).collect();
        list.iter()
            .map(|&(p, slot)| match_value(world, world.player(p), slot) + if stars { crate::stars::bonus_among(world, &ids, p) as f64 } else { 0.0 })
            .sum()
    };
    // what a second yellow would cost: the side with one fewer, for the rest of the match
    let red_risk: Vec<(PlayerId, f64)> = s
        .booked
        .iter()
        .map(|&b| {
            let without: Vec<(PlayerId, i32)> = mine.iter().copied().filter(|&(p, _)| p != b).collect();
            let loss = before.points() - evaluate(world, s, &without).points();
            (b, second_yellow_chance(s) * loss.max(0.0))
        })
        .collect();
    let mut changes = Vec::new();
    for _ in 0..max.clamp(0, MAX_CHANGES) {
        let no_keeper = keeper_missing(&mine);
        let now = total(&mine);
        let mut best: Option<(f64, Change, Vec<(PlayerId, i32)>)> = None;
        for index in 0..mine.len() {
            let (leaving, slot) = mine[index];
            let injured = s.injured.contains(&leaving);
            let booked = red_risk.iter().find(|(p, _)| *p == leaving).map_or(0.0, |&(_, r)| r);
            let decided = before.win.max(before.loss) >= DECIDED;
            let resting = tired(leaving) || decided && world.player(leaving).fitness < FRESH;
            let gap = if decided { SPARE_GAP } else { SIMILAR };
            for &coming in &bench {
                for place in places_for(world, &mine, index, coming) {
                    let keeper_in = no_keeper && place == 1;
                    let mut next = mine.clone();
                    next[index] = (coming, place);
                    // the engine leaves a human side with fewer than two centre backs almost
                    // without a defence (`engine::centre_backs`), which the model does not see
                    if stars && centre_backs(&next) < centre_backs(&mine).min(2) {
                        continue;
                    }
                    // a tired player goes off for a fresher one about as good now in a place of
                    // his line (a little weaker when the match is decided), the side about as
                    // strong with him: a star takes his line's bonus with him
                    let rested = resting
                        && !tired(coming)
                        && world.player(coming).fitness > world.player(leaving).fitness
                        && line(place) == line(slot)
                        && total(&next) >= now - gap;
                    if look == Look::Urgent && !(injured || keeper_in || rested && place == slot) {
                        continue;
                    }
                    let after = evaluate(world, s, &next);
                    let model = after.points() - before.points();
                    let bonus = if injured { INJURED_BONUS } else { 0.0 } + booked + if rested { TIRED_BONUS } else { 0.0 };
                    let gain = model + bonus;
                    if gain <= MIN_GAIN || best.as_ref().is_some_and(|b| gain <= b.0) {
                        continue;
                    }
                    let reason = if injured {
                        Reason::Injured
                    } else if keeper_in {
                        Reason::Keeper
                    } else if booked > model.max(0.0) {
                        Reason::Booked
                    } else if line(place) > line(slot) {
                        Reason::MoreAttack
                    } else if line(place) < line(slot) {
                        Reason::MoreDefence
                    } else if rested && model < MIN_GAIN {
                        Reason::Tired
                    } else {
                        Reason::Stronger
                    };
                    best = Some((gain, Change { leaving, coming, slot: place, reason, before, after }, next));
                }
            }
        }
        let Some((_, change, next)) = best else { break };
        mine = next;
        bench.retain(|&p| p != change.coming);
        before = change.after;
        changes.push(change);
    }
    changes
}

/// The tactic the coach would play now, when it adds to the forecast.
pub fn suggest_tactic(world: &World, s: &InPlay) -> Option<TacticChange> {
    let current = s.tactics[s.side];
    let p = measure_in_play(world, s, &s.pitch[s.side], current);
    let before = forecast(world, &p, s.side, s.score, s.remaining);
    let (tactic, after) = best_tactic(world, &p, s.side, s.tactics[1 - s.side], s.score, s.remaining);
    let gain = tactic_value(&after, tactic, s.remaining) - tactic_value(&before, current, s.remaining);
    (tactic != current && gain > MIN_GAIN).then_some(TacticChange { tactic, before, after })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_assignment_gives_each_place_its_best_player_overall() {
        // greedy would give the first place to the first player (9) and leave 1 for the second
        let cost = vec![vec![-9, -8], vec![-8, -1]];
        assert_eq!(assign(&cost), vec![1, 0]);
    }

    #[test]
    fn a_lead_with_no_time_left_is_a_win() {
        let p = TacticsMatch::default();
        let world = World::default();
        let f = forecast(&world, &p, 0, [2, 1], 0.0);
        assert!((f.win - 1.0).abs() < 1e-9);
        assert!(f.draw.abs() < 1e-9 && f.loss.abs() < 1e-9);
    }

    use brasfoot_model::saved::Player;

    /// Two fictional sides in a 4-4-2 (`FORMATIONS[4]`), everyone of strength 50 and full energy,
    /// and the home side's bench with the strengths given (midfielders).
    fn match_with_bench(bench: &[i32]) -> (World, InPlay) {
        let mut world = World::default();
        // the players' strength is their value in any place of their position
        world.game.individual_skills = false;
        let add = |world: &mut World, slot: i32, strength: i32| {
            let id = PlayerId(world.players.len() as u32);
            world.players.push(Player { position: SLOT_ROLE[slot as usize][0], slot, strength, fitness: 100, ..Default::default() });
            id
        };
        let mut s = InPlay { remaining: 0.5, substitutions_left: 5, ..Default::default() };
        for side in 0..2 {
            s.pitch[side] = FORMATIONS[4].iter().map(|&slot| (add(&mut world, slot, 50), slot)).collect();
        }
        s.bench = bench.iter().map(|&strength| add(&mut world, 15, strength)).collect();
        (world, s)
    }

    #[test]
    fn a_tired_player_goes_off_for_a_fresh_one_of_about_his_level() {
        let (mut world, s) = match_with_bench(&[48]);
        let (tired, slot) = *s.pitch[0].iter().find(|&&(_, slot)| slot == 14).expect("a midfielder in 14");
        world.player_mut(tired).fitness = TIRED_OUT - 5;
        let changes = suggest_changes(&world, &s, Look::Urgent, 5);
        assert_eq!(changes.len(), 1);
        assert_eq!((changes[0].leaving, changes[0].coming, changes[0].slot), (tired, s.bench[0], slot));
        assert_eq!(changes[0].reason, Reason::Tired);
    }

    #[test]
    fn a_tired_player_stays_when_the_bench_is_much_weaker() {
        let (mut world, s) = match_with_bench(&[40]);
        let (tired, _) = *s.pitch[0].iter().find(|&&(_, slot)| slot == 14).expect("a midfielder in 14");
        world.player_mut(tired).fitness = TIRED_OUT - 5;
        assert!(suggest_changes(&world, &s, Look::Urgent, 5).is_empty());
    }

    #[test]
    fn with_everyone_fresh_and_fit_nothing_is_urgent() {
        let (world, s) = match_with_bench(&[70]);
        // a much better reserve is a change for the score checks, not an urgent one
        assert!(suggest_changes(&world, &s, Look::Urgent, 5).is_empty());
        assert!(!suggest_changes(&world, &s, Look::Everything, 5).is_empty());
    }

    #[test]
    fn half_time_leaves_half_the_match() {
        assert!((remaining_share(2, 0) - 0.5).abs() < 1e-9);
        assert!(remaining_share(1, 0) > 0.99);
        assert_eq!(remaining_share(2, 60), 0.0);
    }
}
