//! Not in the original, where the national teams offer a human coach their job by his
//! reputation or his club's, whichever is higher (so a coach of a big club hears from them on
//! his first day): the coach ranking. Every coach gets points for his titles (each worth its
//! full points for four seasons, then a fifth less each year), his results of the last two
//! seasons and his years in the job; an AI coach starts from points by his reputation. A human
//! coach hears from the national teams only from [`OFFER_MIN`] points, and from those about as
//! strong as his place in the ranking.

use brasfoot_model::ids::{ClubId, CoachId};
use brasfoot_model::saved::{CompetitionKind, Trophy};
use brasfoot_model::world::World;

/// The points from which the national teams offer a human coach their job.
pub const OFFER_MIN: f64 = 25.0;
/// The most the results of the last two seasons give.
const RESULTS_MAX: f64 = 15.0;
/// The most the years in the job give, one a season.
const YEARS_MAX: f64 = 10.0;
/// The seasons a title keeps its full points; it loses a fifth each year after.
const FRESH_SEASONS: i32 = 4;
const YEARLY_LOSS: f64 = 0.8;
/// The national teams offering at most.
const OFFERS: usize = 4;

/// What a title of a club competition is worth.
fn club_title(world: &World, t: &Trophy) -> f64 {
    let Some(c) = t.competition else { return 0.0 };
    let comp = world.competition(c);
    use CompetitionKind::*;
    match comp.class {
        NationalLeague => match t.competition_subkind.max(comp.division) {
            ..=1 => 20.0,
            2 => 6.0,
            3 => 3.0,
            _ => 2.0,
        },
        NationalCup => 10.0,
        NationalSuperCup => 4.0,
        StateChampionship => {
            if t.competition_subkind <= 1 {
                3.0
            } else {
                1.0
            }
        }
        RegionalCup => 3.0,
        Libertadores | ChampionsLeague => 35.0,
        CafChampionsLeague | AfcChampionsLeague => 20.0,
        ConcacafChampionsCup => 15.0,
        OfcChampionsLeague => 8.0,
        CopaSudamericana | EuropaLeague => 15.0,
        ConferenceLeague => 8.0,
        SuperCupD | SuperCupE => 6.0,
        IntercontinentalCup => 40.0,
        // the Super Mundial is the friendly tournament under its name
        FriendlyTournament if comp.name.contains("Mundial") => 40.0,
        _ => 0.0,
    }
}

/// What a title of a national teams' competition is worth.
fn national_title(class: CompetitionKind) -> f64 {
    use CompetitionKind::*;
    match class {
        WorldCup => 60.0,
        EuropeanChampionship | CopaAmerica => 30.0,
        AfricaCupOfNations | AsianCup | GoldCup => 20.0,
        OceaniaNationsCup => 10.0,
        Finalissima | NationsLeagueM | NationsLeagueN => 10.0,
        _ => 0.0,
    }
}

/// The share of its points a title of `season` keeps now.
fn freshness(now: i32, season: i32) -> f64 {
    let ago = now - season;
    if ago < FRESH_SEASONS { 1.0 } else { YEARLY_LOSS.powi(ago - FRESH_SEASONS + 1) }
}

/// The points by reputation an AI coach starts from.
fn by_reputation(reputation: i32) -> f64 {
    match reputation {
        5.. => 60.0,
        4 => 35.0,
        3 => 18.0,
        2 => 8.0,
        1 => 3.0,
        _ => 0.0,
    }
}

/// A coach's points: titles, results and years.
pub fn points(world: &World, coach: CoachId) -> f64 {
    let co = world.coach(coach);
    let now = world.season();
    let mut titles: f64 = co.trophies.iter().map(|t| club_title(world, t) * freshness(now, t.season)).sum();
    // the national teams' titles are kept in the competitions' records
    for comp in &world.competitions {
        let worth = national_title(comp.class);
        if worth <= 0.0 {
            continue;
        }
        for edition in &comp.titles {
            if edition.champion_coach >= 0 && edition.champion_coach == co.id {
                titles += worth * freshness(now, edition.season);
            }
        }
    }
    // the results of this season and the last
    let (mut games, mut won) = (0, 0.0);
    for s in co.seasons.iter().filter(|s| s.season >= now - 1) {
        let draws = (s.games - s.wins - s.losses).max(0);
        games += s.games;
        won += 3.0 * s.wins as f64 + draws as f64;
    }
    let results = if games > 0 {
        let share = won / (3.0 * games as f64);
        RESULTS_MAX * ((share - 0.5) / 0.3).clamp(0.0, 1.0) * (games as f64 / 30.0).min(1.0)
    } else {
        0.0
    };
    let mut years: Vec<i32> = co.seasons.iter().filter(|s| s.games > 0).map(|s| s.season).collect();
    years.sort_unstable();
    years.dedup();
    let own = titles + results + (years.len() as f64).min(YEARS_MAX);
    if co.human { own } else { own.max(by_reputation(co.reputation)) }
}

/// Every coach with his points, best first.
pub fn ranking(world: &World) -> Vec<(CoachId, f64)> {
    let mut list: Vec<(CoachId, f64)> = world.game.coaches.iter().map(|&c| (c, points(world, c))).collect();
    list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    list
}

/// A coach's place in the ranking (1 for the first) and his points.
pub fn place(world: &World, coach: CoachId) -> Option<(usize, f64)> {
    ranking(world).iter().position(|&(c, _)| c == coach).map(|i| (i + 1, points(world, coach)))
}

/// The national teams among `teams` that offer `coach` their job: none under [`OFFER_MIN`]
/// points; otherwise up to four of about the strength of his place in the ranking (the strongest
/// team for the first coach, the 30th or so for the 30th).
pub fn offers(world: &World, coach: CoachId, teams: &[ClubId]) -> Vec<ClubId> {
    let list = ranking(world);
    let Some(rank) = list.iter().position(|&(c, _)| c == coach) else { return Vec::new() };
    if list[rank].1 < OFFER_MIN {
        return Vec::new();
    }
    let rank = (rank + 1) as f64;
    let mut by_strength: Vec<(ClubId, f64)> = teams.iter().map(|&t| (t, crate::national_job::team_strength(world, t))).collect();
    by_strength.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut near: Vec<(ClubId, f64)> = by_strength
        .iter()
        .enumerate()
        .map(|(i, &(t, _))| (t, ((i + 1) as f64 / rank).ln().abs()))
        // from half his place to twice it
        .filter(|&(_, d)| d <= std::f64::consts::LN_2 + 1e-9)
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near.into_iter().take(OFFERS).map(|(t, _)| t).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_keeps_its_points_for_four_seasons() {
        assert_eq!(freshness(2030, 2030), 1.0);
        assert_eq!(freshness(2030, 2027), 1.0);
        assert!((freshness(2030, 2026) - 0.8).abs() < 1e-9);
        assert!((freshness(2030, 2025) - 0.64).abs() < 1e-9);
    }
}
