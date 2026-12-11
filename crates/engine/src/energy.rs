//! Not in the original, where every player is back to about full energy at the next match day:
//! energy carries over from match to match. A whole match takes about 34 points from a player
//! away (31 at home), more if he runs more (his place, his age, his side's marking and bonus);
//! he gets back 6 points a day of rest, more when young and less when old, more or less by the
//! week's training load, and the club's doctor adds more (a share sure and a share drawn). A
//! week between matches brings anyone back; two matches a week call for changes in the line-up.
//! The human's doctor is the one he hires in the coaching staff; an AI club's doctor goes with
//! its reputation. Age and energy also weigh on the chance of an injury in a match
//! ([`injury_risk`]). With energy ignored (`mods.energy_ignored`) the original's own rules stay.

use brasfoot_model::ids::{ClubId, MatchId};
use brasfoot_model::mods::{StaffRole, TrainingLoad};
use brasfoot_model::player::position;
use brasfoot_model::saved::Player;
use brasfoot_model::world::World;

use crate::tables::SLOT_ROLE;

/// What a day of rest gives back to everyone, in energy points.
pub const DAILY: f64 = 6.0;
/// What each level of the doctor adds to a day of rest for sure; as much again may come on
/// top, drawn. A doctor of level 5 gives 3 more a day and up to 3 more drawn.
pub const DOCTOR_DAILY: f64 = 0.6;
/// The doctor's highest level.
pub const DOCTOR_MAX: i32 = 5;
/// What a player loses every seven minutes on the pitch before his place, age and marking:
/// a match ticks about 14 times and takes about 34 points (it took 40 before the training
/// loads came, which tire too).
const TICK: f64 = 2.35;
/// What a match at home takes of what it takes away.
pub const HOME: f64 = 0.9;

/// The energy a player of `age` gets back over `days` of rest with a doctor of `level` (0
/// without one) under a week's training `load`, `draw` (0 to 1) being the luck of the doctor's
/// drawn share.
pub fn recovery(level: i32, days: i64, draw: f64, age: i32, load: TrainingLoad) -> i32 {
    let per_day = DAILY + age_rest(age) + load_rest(load) + DOCTOR_DAILY * level.clamp(0, DOCTOR_MAX) as f64 * (1.0 + draw.clamp(0.0, 1.0));
    (days.clamp(0, 60) as f64 * per_day.max(1.0)).round() as i32
}

/// What a day of rest gives back more (or less) by age: the young get over a match sooner.
pub fn age_rest(age: i32) -> f64 {
    match age {
        ..=19 => 1.2,
        ..=21 => 1.0,
        ..=23 => 0.6,
        ..=26 => 0.3,
        ..=29 => 0.0,
        ..=31 => -0.2,
        ..=33 => -0.4,
        ..=35 => -0.6,
        _ => -0.8,
    }
}

/// What a day of rest gives back more (or less) by the week's training load.
pub fn load_rest(load: TrainingLoad) -> f64 {
    match load {
        TrainingLoad::Light => 1.0,
        TrainingLoad::Moderate => 0.0,
        TrainingLoad::Heavy => -1.5,
    }
}

/// How much faster (or slower) the players of a club grow by the week's training load.
pub fn load_growth(load: TrainingLoad) -> f64 {
    match load {
        TrainingLoad::Light => 0.8,
        TrainingLoad::Moderate => 1.0,
        TrainingLoad::Heavy => 1.3,
    }
}

/// The training load in force this week for `club`'s players: the human club's (picked, or the
/// assistant's pick of the week); the AI trains moderately.
pub fn week_load(world: &World, club: Option<ClubId>) -> TrainingLoad {
    match club {
        Some(c) if staff_club(world) == Some(c) && world.club(c).human => world.mods.training_week_load,
        _ => TrainingLoad::Moderate,
    }
}

/// The chance of an injury in a week of heavy training for a player under
/// [`TRAINING_INJURY_BELOW`] of energy, by age.
pub fn training_injury_chance(age: i32) -> f64 {
    match age {
        ..=21 => 0.008,
        ..=23 => 0.010,
        ..=26 => 0.012,
        ..=29 => 0.015,
        ..=31 => 0.020,
        ..=33 => 0.022,
        ..=35 => 0.024,
        _ => 0.026,
    }
}

/// Under this energy a week of heavy training may injure.
pub const TRAINING_INJURY_BELOW: i32 = 50;

/// How much more than the average a player of `age` with `fitness` gets injured in a match: the
/// young and the fresh less, the old and the tired more. 1 is the original's chance.
pub fn injury_risk(age: i32, fitness: i32) -> f64 {
    let by_age = match age {
        ..=19 => 0.6,
        ..=21 => 0.7,
        ..=23 => 0.8,
        ..=26 => 0.9,
        ..=29 => 1.0,
        ..=31 => 1.1,
        ..=33 => 1.2,
        ..=35 => 1.3,
        _ => 1.4,
    };
    let by_energy = match fitness {
        80.. => 0.8,
        60..=79 => 1.0,
        40..=59 => 1.3,
        20..=39 => 1.6,
        _ => 2.0,
    };
    by_age * by_energy
}

/// The original's chance of an injury of one player in one tiring (seven minutes): about one
/// injury in nine matches for each side.
pub const INJURY_PER_TICK: f64 = 0.00035;

/// A number from 0 to 1 fixed by its inputs, for the draws that must not take from the match's
/// random sequence.
pub fn unit(parts: &[u64]) -> f64 {
    let mut h: u64 = 0x9e37_79b9_7f4a_7c15;
    for &p in parts {
        h ^= p.wrapping_add(0x9e37_79b9_7f4a_7c15).wrapping_add(h << 6).wrapping_add(h >> 2);
        h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        h ^= h >> 31;
    }
    (h >> 11) as f64 / (1u64 << 53) as f64
}

/// What a side's players tire more (or less) in `m`: less at home, more with a bonus promised.
pub fn match_load(world: &World, m: MatchId, club: Option<ClubId>) -> f64 {
    let Some(club) = club else { return 1.0 };
    let home = world.game_match(m).home == Some(club) && !crate::engine::is_neutral(world, m);
    (if home { HOME } else { 1.0 }) * crate::incentive::tiring(world, club)
}

/// The club whose staff the human hires (`Diretor.meuClube()`): the first human coach's club.
pub fn staff_club(world: &World) -> Option<ClubId> {
    world.game.human_coaches.first().and_then(|&c| world.coach(c).club_id)
}

/// The doctor's level for a club's players: the human's hired one (none hired, 0); an AI
/// club's by its reputation, 1 to 5.
pub fn doctor_level(world: &World, club: Option<ClubId>) -> i32 {
    let Some(club) = club else { return 0 };
    if staff_club(world) == Some(club) {
        return world.mods.staff.hired(StaffRole::Doctor).map_or(0, |m| m.level);
    }
    world.club(club).reputation.clamp(1, DOCTOR_MAX)
}

/// How much more than the average a place runs: the keeper hardly, the centre-backs less, the
/// full-backs and midfielders more.
fn place_factor(place: i32) -> f64 {
    match place {
        position::GOALKEEPER => 0.25,
        position::CENTRE_BACK => 0.85,
        position::FULL_BACK => 1.15,
        position::MIDFIELDER => 1.1,
        _ => 1.0,
    }
}

/// How much more an age tires.
fn age_factor(age: i32) -> f64 {
    match age {
        ..=19 => 0.85,
        ..=21 => 0.9,
        ..=23 => 0.95,
        ..=29 => 1.0,
        ..=31 => 1.05,
        ..=33 => 1.1,
        ..=35 => 1.15,
        _ => 1.2,
    }
}

/// How much more the side's marking tires: light, heavy, very heavy.
fn marking_factor(marking: i32) -> f64 {
    match marking {
        1 => 1.1,
        2 => 1.2,
        _ => 1.0,
    }
}

/// What a player loses every seven minutes on the pitch, in energy points: by the place he
/// plays (his slot's, or his position's off the pitch), his age and his side's marking.
pub fn tick(player: &Player, marking: i32) -> f64 {
    tick_in(player, player.slot, marking)
}

/// [`tick`] with the player in `slot`.
pub fn tick_in(player: &Player, slot: i32, marking: i32) -> f64 {
    let place = usize::try_from(slot).ok().filter(|&s| s > 0 && s < SLOT_ROLE.len()).map_or(player.position, |s| SLOT_ROLE[s][0]);
    TICK * place_factor(place) * age_factor(player.age) * marking_factor(marking)
}

/// The marking (`tactics[2]`) a club plays with: 0 light, 1 heavy, 2 very heavy.
pub fn marking(world: &World, club: Option<ClubId>) -> i32 {
    club.and_then(|c| world.club(c).tactics.get(2).copied()).filter(|m| (0..3).contains(m)).unwrap_or(0)
}

/// About half of what a whole match takes: the energy a player loses on average through it.
pub const HALF_MATCH: i32 = 20;

/// Under this energy the AI rests a player when it can, so he gets back to it.
const REST_BELOW: i32 = 70;
/// What the AI takes off a player's worth for each point of energy under [`REST_BELOW`].
const REST_LOSS: f64 = 0.01;

/// The share of his value the AI counts a player at when it picks its line-up: what he keeps
/// through a match he would start with his energy now (`value::fitness_factor` at his average
/// energy in it), less a point for each point under 70, so a tired player rests for a fresh one
/// of about his level and a worn-out one for anyone. 100% from 80 up, 94% at 70, 79% at 60,
/// 66% at 50, 42% at 30.
pub fn pick_share(world: &World, player: &Player) -> f64 {
    let rest = 1.0 - (REST_BELOW - player.fitness).max(0) as f64 * REST_LOSS;
    crate::value::fitness_factor(world, player.fitness - HALF_MATCH) * rest
}

/// Whether energy carries over from match to match (not with energy ignored).
pub fn carries_over(world: &World) -> bool {
    !world.mods.energy_ignored
}

/// What a player gets back on joining his national team, over his energy at the end of his
/// last match for his club.
pub const NATIONAL_REST: i32 = 25;

/// The energy a player starts a match of his national team with: his energy at the end of his
/// last match for his club and [`NATIONAL_REST`], or what he has when he rested more since.
/// Whoever played no match for a club since keeps what he has.
pub fn national_start(player: &Player) -> i32 {
    match player.club_match_energy {
        Some(end) => player.fitness.max((end + NATIONAL_REST).clamp(0, 100)),
        None => player.fitness,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_national_team_gets_its_players_from_their_last_club_match() {
        let mut p = Player { fitness: 46, club_match_energy: Some(40), ..Default::default() };
        assert_eq!(national_start(&p), 65);
        // rested more since than the national team gives
        p.fitness = 80;
        assert_eq!(national_start(&p), 80);
        p.club_match_energy = Some(90);
        assert_eq!(national_start(&p), 100);
        p.club_match_energy = None;
        p.fitness = 30;
        assert_eq!(national_start(&p), 30);
    }

    #[test]
    fn a_whole_match_takes_about_thirty_four() {
        let mut p = Player::default();
        p.age = 27;
        p.position = position::FORWARD;
        p.slot = -1;
        let whole = tick(&p, 0) * 14.5;
        assert!((32.0..=36.0).contains(&whole), "{whole}");
        assert!((30.0..=32.0).contains(&(whole * HOME)), "{whole}");
        p.position = position::MIDFIELDER;
        p.age = 28;
        assert!(tick(&p, 2) * 14.5 > 42.0);
        p.position = position::GOALKEEPER;
        assert!(tick(&p, 0) * 14.5 < 10.0);
    }

    #[test]
    fn a_week_of_rest_brings_back_a_whole_match() {
        let m = TrainingLoad::Moderate;
        assert_eq!(recovery(0, 4, 0.0, 28, m), 24);
        assert_eq!(recovery(5, 4, 0.0, 28, m), 36);
        assert_eq!(recovery(5, 4, 1.0, 28, m), 48);
        assert!(recovery(0, 7, 0.0, 28, m) >= 40);
        // a week of heavy training brings back most of a match; less for a veteran
        assert_eq!(recovery(0, 7, 0.0, 28, TrainingLoad::Heavy), 32);
        assert_eq!(recovery(0, 7, 0.0, 36, TrainingLoad::Heavy), 26);
        // three days between matches: light, moderate, heavy
        assert_eq!([TrainingLoad::Light, m, TrainingLoad::Heavy].map(|l| recovery(0, 3, 0.0, 28, l)), [21, 18, 14]);
    }

    #[test]
    fn the_young_and_fresh_get_injured_less() {
        assert!(injury_risk(20, 90) < 0.6);
        assert!((injury_risk(28, 70) - 1.0).abs() < 1e-9);
        assert!(injury_risk(34, 45) < 1.8);
        assert!(injury_risk(34, 45) > 1.5);
        let draws: Vec<f64> = (0..1000u64).map(|i| unit(&[7, i])).collect();
        assert!(draws.iter().all(|d| (0.0..1.0).contains(d)));
        let mean = draws.iter().sum::<f64>() / 1000.0;
        assert!((0.45..0.55).contains(&mean), "{mean}");
    }
}
