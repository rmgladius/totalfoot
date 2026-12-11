// Not in the original: the human coach's job at a national team. The federation and the fans
// judge each match by the rival's strength and each tournament by a target from the team's
// strength among the others; below `NationalJob::SACKED_BELOW` of the federation's confidence
// the coach is sacked. The squad of a tournament is confirmed before its first match and stays
// locked while the team plays a short one (on match days only in the qualifiers). The World
// Cup rewards its champions and the clubs that gave players.

use brasfoot_model::ids::{ClubId, CoachId, CompetitionId, MatchId};
use brasfoot_model::mods::{NationalJob, NationalTournament, WorldCupWin};
use brasfoot_model::saved::{CompetitionKind, Message, StageKind};
use brasfoot_model::world::World;

use crate::Sim;

/// The sender of the federation's messages to the coach of its national team.
pub const NATIONAL_SENDER: i32 = 37;
/// The sender of the World Cup's messages to the clubs' coaches.
pub const WORLD_CUP_SENDER: i32 = 38;

/// The federation's messages (`message_id`).
pub mod note {
    pub const WIN: i32 = 1;
    pub const BIG_WIN: i32 = 2;
    pub const WIN_STRONGER: i32 = 3;
    pub const DRAW: i32 = 4;
    pub const DRAW_STRONGER: i32 = 5;
    pub const DRAW_WEAKER: i32 = 6;
    pub const LOSS: i32 = 7;
    pub const LOSS_WEAKER: i32 = 8;
    pub const BIG_LOSS: i32 = 9;
    pub const LOSS_STRONGER: i32 = 10;
    pub const CHAMPION: i32 = 20;
    pub const TARGET_MET: i32 = 21;
    pub const TARGET_MISSED: i32 = 22;
    pub const TARGET_FAILED: i32 = 23;
    pub const NO_TARGET: i32 = 24;
    pub const PLACE_MET: i32 = 25;
    pub const PLACE_MISSED: i32 = 26;
    pub const NOT_QUALIFIED_EXPECTED: i32 = 27;
    pub const QUALIFIED_UNEXPECTED: i32 = 28;
    pub const WARNING: i32 = 30;
    pub const SACKED: i32 = 31;
    pub const WORLD_CHAMPIONS: i32 = 40;
    pub const CLUB_PAID: i32 = 41;
}

/// A knockout round the team did not reach: out in the groups.
pub const GROUPS: i32 = 64;
/// What the World Cup pays a club for each player it gave, and for each champion.
pub const WORLD_CUP_PER_PLAYER: i32 = 2_000_000;
pub const WORLD_CUP_PER_CHAMPION: i32 = 5_000_000;
/// How much a world champion's market value grows with his titles (1 to 6 or more).
pub const WORLD_CUP_VALUE: [f64; 7] = [1.0, 1.2, 1.35, 1.45, 1.52, 1.57, 1.6];
/// A rival this much weaker or stronger (in the average of the best eleven) changes how a
/// result is judged.
const GAP: f64 = 3.0;
/// What a match is expected to give (1 a win, a half a draw) grows this much for each point
/// the side is stronger: about what the engine gives (even sides about a half, seven points up
/// about 0.6).
const EXPECTED_PER_POINT: f64 = 0.015;
/// The confidence a match moves at most, for a result against all odds.
const MATCH_WEIGHT: f64 = 12.0;
/// Below this the coach is warned; back above [`CALM`], he may be warned again.
const WARN_BELOW: i32 = 30;
const CALM: i32 = 40;

/// The competitions of national teams whose squad the coach confirms: the cups, the
/// qualifiers, the Finalíssima and the Nations League.
pub fn tournament(world: &World, c: CompetitionId) -> bool {
    matches!(world.competition(c).kind, 7 | 9 | 13 | 14)
}

/// The short ones lock the squad from the first match until the team is out.
pub fn short_tournament(world: &World, c: CompetitionId) -> bool {
    matches!(world.competition(c).kind, 7 | 13)
}

/// The average of a team's best eleven by their best value.
pub fn team_strength(world: &World, team: ClubId) -> f64 {
    let mut values: Vec<i32> = world.club(team).squad.iter().map(|&p| brasfoot_engine::tactics::best_value(world, p)).collect();
    values.sort_unstable_by(|a, b| b.cmp(a));
    let top = &values[..values.len().min(11)];
    if top.is_empty() { 0.0 } else { top.iter().sum::<i32>() as f64 / top.len() as f64 }
}

/// The job of the human coach at a national team.
pub fn job_of(world: &World, team: ClubId) -> Option<&NationalJob> {
    world.mods.national_jobs.iter().find(|j| j.team == team)
}

/// The job, made when the coach has none yet (he took the team before jobs were kept).
fn job_mut(world: &mut World, coach: CoachId, team: ClubId) -> &mut NationalJob {
    let jobs = &mut world.mods.national_jobs;
    let i = match jobs.iter().position(|j| j.team == team && j.coach == coach) {
        Some(i) => i,
        None => {
            jobs.retain(|j| j.team != team && j.coach != coach);
            jobs.push(NationalJob::new(coach, team));
            jobs.len() - 1
        }
    };
    &mut jobs[i]
}

/// The unplayed match of a team today in one of the national tournaments.
fn tournament_match_today(world: &World, team: ClubId) -> Option<(CompetitionId, MatchId)> {
    let day = world.game.days.get(world.game.day.max(0) as usize)?;
    day.matches.iter().find_map(|&m| {
        let g = world.game_match(m);
        if g.played || (g.home != Some(team) && g.away != Some(team)) {
            return None;
        }
        g.competition.filter(|&c| tournament(world, c)).map(|c| (c, m))
    })
}

fn edition(job: &NationalJob, c: CompetitionId, season: i32) -> Option<&NationalTournament> {
    job.tournaments.iter().find(|t| t.competition == c && t.season == season)
}

/// The tournament match of a human coach's national team waiting today whose squad he has not
/// confirmed yet.
pub fn confirmation_pending(world: &World, team: ClubId) -> Option<(CompetitionId, MatchId)> {
    if !world.club(team).human {
        return None;
    }
    let (c, m) = tournament_match_today(world, team)?;
    let confirmed = job_of(world, team).and_then(|j| edition(j, c, world.season())).is_some_and(|t| t.confirmed);
    (!confirmed).then_some((c, m))
}

/// The tournament that locks the squad of a human coach's national team now: a short one from
/// its first match until the team is out; the qualifiers on a match day, once confirmed.
pub fn squad_locked(world: &World, team: ClubId) -> Option<CompetitionId> {
    let job = job_of(world, team)?;
    let season = world.season();
    if let Some(t) = job.tournaments.iter().find(|t| t.season == season && !t.judged && !t.games.is_empty() && short_tournament(world, t.competition)) {
        return Some(t.competition);
    }
    let (c, _) = tournament_match_today(world, team)?;
    edition(job, c, season).is_some_and(|t| t.confirmed).then_some(c)
}

/// The coach confirms the squad of his national team for the tournament it plays today.
pub fn confirm_squad(world: &mut World, team: ClubId) -> bool {
    let Some(coach) = world.club(team).coach.filter(|&k| world.coach(k).human) else { return false };
    let Some((c, m)) = tournament_match_today(world, team) else { return false };
    let season = world.season();
    let fresh = new_tournament(world, team, c, m);
    let job = job_mut(world, coach, team);
    match job.tournaments.iter_mut().find(|t| t.competition == c && t.season == season) {
        Some(t) => t.confirmed = true,
        None => job.tournaments.push(NationalTournament { confirmed: true, ..fresh }),
    }
    true
}

/// The teams a tournament's target compares against and whether it is a place in a table:
/// the whole field of a cup; the group or the table of the qualifiers.
fn field(world: &World, team: ClubId, c: CompetitionId, m: MatchId) -> (Vec<ClubId>, bool) {
    let Some(stage) = world.game_match(m).stage else { return (vec![team], false) };
    let s = world.stage(stage);
    if short_tournament(world, c) || s.class == StageKind::Knockout {
        let main = world.competition(c).main_stage.map(|x| world.stage(x).clubs.clone()).filter(|v| !v.is_empty());
        return (main.unwrap_or_else(|| s.clubs.clone()), false);
    }
    let group = s.groups.iter().find(|g| g.clubs.contains(&team)).map(|g| g.clubs.clone());
    (group.unwrap_or_else(|| s.clubs.clone()), true)
}

/// A tournament as the team starts it, with its target: in a cup, the knockout round the
/// team's rank by strength asks for (the final for the strongest, the semi-finals for the next
/// three, the quarter-finals to the eighth, the last 16 to the 16th); in a table, its rank.
fn new_tournament(world: &World, team: ClubId, c: CompetitionId, m: MatchId) -> NationalTournament {
    let (clubs, league) = field(world, team, c, m);
    let own = team_strength(world, team);
    let rank = 1 + clubs.iter().filter(|&&x| x != team && team_strength(world, x) > own).count();
    // in the qualifiers the strongest third (and the strongest) must qualify
    let target = if league {
        (rank == 1 || rank * 3 <= clubs.len()) as i32
    } else if clubs.len() <= 2 {
        0
    } else {
        let k = match rank {
            1 => 2,
            2..=4 => 4,
            5..=8 => 8,
            9..=16 => 16,
            _ => 0,
        };
        // a round the cup does not have is no target
        if k as usize >= clubs.len() { 0 } else { k }
    };
    NationalTournament { competition: c, season: world.season(), confirmed: false, target, league, games: Vec::new(), judged: false }
}

/// The target the federation sets for the tournament a team plays today, and whether it is a
/// place in a table.
pub fn target_today(world: &World, team: ClubId) -> Option<(i32, bool)> {
    let (c, m) = tournament_match_today(world, team)?;
    let t = new_tournament(world, team, c, m);
    Some((t.target, t.league))
}

/// Whether a team qualified for the cup its qualifiers lead to (the Euro's or the World Cup).
fn qualified(world: &World, team: ClubId, qualifiers: CompetitionId) -> bool {
    let cup = if world.competition(qualifiers).class == CompetitionKind::EuroQualifiers { world.game.european_championship } else { world.game.world_cup };
    let country = world.game.countries.iter().copied().find(|&k| world.country(k).national_team == Some(team));
    cup.zip(country).is_some_and(|(cup, country)| world.competition(cup).list_ym.contains(&country))
}

/// The knockout round of a match, by the teams left in it.
fn knockout_round_size(world: &World, m: MatchId) -> Option<i32> {
    let stage = world.game_match(m).stage?;
    world.stage(stage).rounds.iter().find(|r| r.first_leg.contains(&m) || r.second_leg.contains(&m)).map(|r| r.club_count)
}

/// The first knockout round of a cup, by the teams in it.
fn first_knockout_size(world: &World, c: CompetitionId, games: &[MatchId]) -> Option<i32> {
    let comp = world.competition(c);
    let stage = games
        .iter()
        .filter_map(|&m| world.game_match(m).stage)
        .find(|&s| world.stage(s).class == StageKind::Knockout)
        .or_else(|| comp.main_stage.and_then(|s| world.stage(s).knockout))
        .or(comp.knockout)?;
    world.stage(stage).rounds.first().map(|r| r.club_count)
}

/// How a match went for a team: its goals, the rival's and the rival's strength against its own.
fn result(world: &World, team: ClubId, m: MatchId) -> (i32, i32, ClubId, f64) {
    let g = world.game_match(m);
    let home = g.home == Some(team);
    let (mut own, mut other) = if home { (g.home_goals, g.away_goals) } else { (g.away_goals, g.home_goals) };
    let rival = if home { g.away } else { g.home }.expect("both sides");
    // a tie settled on penalties counts as won or lost by one
    if own == other && g.went_to_penalties {
        if g.winner == Some(team) {
            own += 1;
        } else {
            other += 1;
        }
    }
    (own, other, rival, team_strength(world, team) - team_strength(world, rival))
}

/// The note on a match and how much it moves the federation's and the fans' confidence: the
/// result against what was expected of it by the strength of both sides (a win counts 1, a
/// draw a half), so that a team doing what it is worth stays where it is. A loss to a weaker
/// side costs the most, a win over a stronger one gives the most.
fn judge_match(own: i32, other: i32, gap: f64) -> (i32, i32, i32) {
    let margin = (own - other).abs();
    let id = if own > other {
        if gap <= -GAP {
            note::WIN_STRONGER
        } else if margin >= 3 {
            note::BIG_WIN
        } else {
            note::WIN
        }
    } else if own == other {
        if gap <= -GAP {
            note::DRAW_STRONGER
        } else if gap >= GAP {
            note::DRAW_WEAKER
        } else {
            note::DRAW
        }
    } else if margin >= 3 {
        note::BIG_LOSS
    } else if gap >= GAP {
        note::LOSS_WEAKER
    } else if gap <= -GAP {
        note::LOSS_STRONGER
    } else {
        note::LOSS
    };
    let expected = (0.5 + EXPECTED_PER_POINT * gap).clamp(0.15, 0.85);
    let actual = match own.cmp(&other) {
        std::cmp::Ordering::Greater => 1.0,
        std::cmp::Ordering::Equal => 0.5,
        std::cmp::Ordering::Less => 0.0,
    };
    let mut board = (MATCH_WEIGHT * (actual - expected)).round() as i32;
    // a rout counts a little more, the fans' a little more again
    let rout = if margin >= 3 { (own - other).signum() } else { 0 };
    board += rout;
    (id, board, board + rout)
}

/// How many knockout rounds short of the target: 0 when reached.
fn rounds_short(reached: i32, target: i32) -> u32 {
    let mut steps = 0;
    let mut k = target.max(1);
    while k < reached {
        k *= 2;
        steps += 1;
    }
    steps
}

fn push(world: &mut World, coach: CoachId, message: Message) {
    let day = Some(world.today_millis());
    world.coach_mut(coach).messages.push(Message { day, ..message });
}

impl Sim<'_> {
    /// Not in the original, at the end of each day: the jobs of the human coaches at their
    /// national teams. Each match played today is judged with a note from the federation, each
    /// tournament the team is out of is judged against its target; a coach whose federation
    /// lost confidence is warned, then sacked.
    pub(crate) fn national_jobs_after_day(&mut self, matches: &[MatchId]) {
        let world = &*self.world;
        let coached: Vec<(CoachId, ClubId)> = world.game.human_coaches.iter().filter_map(|&c| world.coach(c).national_team.map(|t| (c, t))).collect();
        self.world.mods.national_jobs.retain(|j| coached.contains(&(j.coach, j.team)));
        for (coach, team) in coached {
            job_mut(self.world, coach, team);
            for &m in matches {
                let g = self.world.game_match(m);
                if g.played && (g.home == Some(team) || g.away == Some(team)) {
                    self.national_match(coach, team, m);
                }
            }
            self.national_tournaments_over(coach, team);
            self.national_confidence_check(coach, team);
        }
    }

    /// A match of the national team: its tournament's record, the note and the confidence.
    fn national_match(&mut self, coach: CoachId, team: ClubId, m: MatchId) {
        let competition = self.world.game_match(m).competition;
        let friendly = competition.is_none_or(|c| !tournament(self.world, c));
        if let Some(c) = competition.filter(|_| !friendly) {
            let season = self.world.season();
            let fresh = new_tournament(self.world, team, c, m);
            let job = job_mut(self.world, coach, team);
            let i = match job.tournaments.iter().position(|t| t.competition == c && t.season == season) {
                Some(i) => i,
                None => {
                    job.tournaments.push(fresh);
                    job.tournaments.len() - 1
                }
            };
            if !job.tournaments[i].games.contains(&m) {
                job.tournaments[i].games.push(m);
            }
        }
        let (own, other, _, gap) = result(self.world, team, m);
        let (id, mut board, mut fans) = judge_match(own, other, gap);
        if friendly {
            // a friendly counts half
            board = (board as f64 / 2.0).round() as i32;
            fans = (fans as f64 / 2.0).round() as i32;
        }
        self.national_confidence(coach, team, board, fans);
        let competition = competition.filter(|_| !friendly);
        let message = Message { sender: NATIONAL_SENDER, message_id: id, game: Some(m), competition, value_sc: m.index() as i32 % 2, ..Default::default() };
        push(self.world, coach, message);
    }

    fn national_confidence(&mut self, coach: CoachId, team: ClubId, board: i32, fans: i32) {
        let job = job_mut(self.world, coach, team);
        job.board = (job.board + board).clamp(0, 100);
        job.fans = (job.fans + fans).clamp(0, 100);
    }

    /// The tournaments the team is out of (no match left in them) are judged against their
    /// target.
    fn national_tournaments_over(&mut self, coach: CoachId, team: ClubId) {
        let season = self.world.season();
        let open: Vec<NationalTournament> = job_mut(self.world, coach, team).tournaments.iter().filter(|t| !t.judged && !t.games.is_empty()).cloned().collect();
        for t in open {
            let c = t.competition;
            let world = &*self.world;
            let left = world.matches.iter().any(|g| g.competition == Some(c) && !g.played && (g.home == Some(team) || g.away == Some(team)));
            if left {
                continue;
            }
            // with no match left the team may still wait for the next round (its group ended
            // before the others): it is out once the tournament went on without it or ended
            let last = *t.games.last().expect("a tournament played");
            let over = if t.league {
                let stage = world.game_match(last).stage;
                !world.matches.iter().any(|g| g.stage == stage && !g.played)
            } else {
                let decided = world.competition(c).titles.last().is_some_and(|x| x.season == t.season);
                let newest = t.games.iter().map(|m| m.index()).max().unwrap_or(0);
                decided || world.matches.iter().skip(newest + 1).any(|g| g.competition == Some(c))
            };
            if !over && t.season == season {
                continue;
            }
            let (id, board, fans, reached) = self.national_tournament_verdict(team, &t);
            if let Some(x) = job_mut(self.world, coach, team).tournaments.iter_mut().find(|x| x.competition == c && x.season == t.season) {
                x.judged = true;
            }
            // a tournament of an earlier season that ended unseen is closed without a verdict
            if t.season != season {
                continue;
            }
            self.national_confidence(coach, team, board, fans);
            let message = Message { sender: NATIONAL_SENDER, message_id: id, competition: Some(c), round: Some(reached), place: Some(t.target), ..Default::default() };
            push(self.world, coach, message);
        }
    }

    /// The note on a tournament the team is out of, the confidence it moves and how far the
    /// team went (the knockout round, [`GROUPS`], or its place in the table).
    fn national_tournament_verdict(&self, team: ClubId, t: &NationalTournament) -> (i32, i32, i32, i32) {
        let world = &*self.world;
        let c = t.competition;
        let id = world.club(team).id;
        let champion = world.competition(c).titles.last().is_some_and(|x| x.season == t.season && x.champion == id);
        let last = *t.games.last().expect("a tournament played");
        let last_knockout = t.games.iter().rev().copied().find(|&m| world.game_match(m).knockout);
        if t.league {
            // the qualifiers: the team qualified for its cup or not, with its place
            let place = world.game_match(last).stage.map_or(0, |s| {
                let s = world.stage(s);
                let table = s.groups.iter().find(|g| g.clubs.contains(&team)).map(|g| &g.clubs).unwrap_or(&s.clubs);
                table.iter().position(|&x| x == team).map_or(0, |i| i as i32 + 1)
            });
            let place = if last_knockout == Some(last) { 0 } else { place };
            return match (qualified(world, team, c), t.target > 0) {
                (true, true) => (note::PLACE_MET, 12, 12, place),
                (true, false) => (note::QUALIFIED_UNEXPECTED, 20, 25, place),
                (false, true) => (note::PLACE_MISSED, -35, -35, place),
                (false, false) => (note::NOT_QUALIFIED_EXPECTED, -3, -3, place),
            };
        }
        let reached = if champion {
            1
        } else {
            last_knockout.and_then(|m| knockout_round_size(world, m)).unwrap_or(GROUPS)
        };
        if champion {
            return (note::CHAMPION, 30, 35, 1);
        }
        // a target past the first knockout round of a smaller cup is no target
        let first = first_knockout_size(world, c, &t.games).unwrap_or(GROUPS);
        let target = if t.target > first { 0 } else { t.target };
        if target == 0 {
            return if reached < GROUPS { (note::NO_TARGET, 8, 8, reached) } else { (note::NO_TARGET, -3, -3, reached) };
        }
        match rounds_short(reached, target) {
            0 => {
                let beyond = rounds_short(target, reached.max(1)) as i32;
                (note::TARGET_MET, 12 + 6 * beyond, 12 + 6 * beyond, reached)
            }
            1 => (note::TARGET_MISSED, -20, -20, reached),
            _ => (note::TARGET_FAILED, -35, -35, reached),
        }
    }

    /// The warning when the federation's confidence falls low, the sacking below the line.
    fn national_confidence_check(&mut self, coach: CoachId, team: ClubId) {
        let job = job_mut(self.world, coach, team);
        let board = job.board;
        if board < NationalJob::SACKED_BELOW {
            self.world.mods.national_jobs.retain(|j| j.team != team);
            push(self.world, coach, Message { sender: NATIONAL_SENDER, message_id: note::SACKED, ..Default::default() });
            self.leave_national_team(coach);
            return;
        }
        if board < WARN_BELOW && !job.warned {
            job.warned = true;
            push(self.world, coach, Message { sender: NATIONAL_SENDER, message_id: note::WARNING, ..Default::default() });
        } else if board >= CALM {
            job.warned = false;
        }
    }

    /// Not in the original: the World Cup's rewards, when its title is decided. Each champion
    /// gets the title (a badge by his name, more market value, an edge in knockout matches);
    /// each club is paid for the players it gave and more for its champions, and the fans of a
    /// human club with champions are happier.
    pub(crate) fn world_cup_rewards(&mut self, c: CompetitionId, champion: Option<ClubId>) {
        if self.world.competition(c).class != CompetitionKind::WorldCup {
            return;
        }
        let season = self.world.season();
        let teams: Vec<ClubId> = {
            let world = &*self.world;
            let mut teams: Vec<ClubId> = Vec::new();
            for g in world.matches.iter().filter(|g| g.competition == Some(c)) {
                for side in [g.home, g.away].into_iter().flatten() {
                    if !teams.contains(&side) {
                        teams.push(side);
                    }
                }
            }
            teams
        };
        let mut paid: Vec<(ClubId, i32, i32)> = Vec::new();
        for &team in &teams {
            let won = Some(team) == champion;
            for p in self.world.club(team).squad.clone() {
                if won {
                    self.world.mods.world_cup_wins.push(WorldCupWin { player: p, season, team });
                    self.compute_market_value(p);
                }
                let Some(club) = self.world.player(p).club else { continue };
                match paid.iter_mut().find(|x| x.0 == club) {
                    Some(x) => {
                        x.1 += 1;
                        x.2 += won as i32;
                    }
                    None => paid.push((club, 1, won as i32)),
                }
            }
        }
        for (club, players, champions) in paid {
            let amount = players * WORLD_CUP_PER_PLAYER + champions * WORLD_CUP_PER_CHAMPION;
            self.world.club_earning(club, amount, 3);
            let Some(coach) = self.world.club(club).coach.filter(|&k| self.world.coach(k).human) else { continue };
            if champions > 0 {
                self.fans_and_board(coach, 5, 0);
            }
            let message = Message { sender: WORLD_CUP_SENDER, message_id: note::CLUB_PAID, competition: Some(c), money: Some(amount as i64), round: Some(players), place: Some(champions), ..Default::default() };
            push(self.world, coach, message);
        }
        if let Some(team) = champion
            && let Some(coach) = self.world.club(team).coach.filter(|&k| self.world.coach(k).human)
        {
            let players = self.world.club(team).squad.len() as i32;
            let message = Message { sender: NATIONAL_SENDER, message_id: note::WORLD_CHAMPIONS, competition: Some(c), round: Some(players), ..Default::default() };
            push(self.world, coach, message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_short_counts_halvings() {
        assert_eq!(rounds_short(8, 8), 0);
        assert_eq!(rounds_short(4, 8), 0);
        assert_eq!(rounds_short(16, 8), 1);
        assert_eq!(rounds_short(GROUPS, 8), 3);
        assert_eq!(rounds_short(2, 1), 1);
    }

    #[test]
    fn a_loss_to_a_weaker_side_weighs_most() {
        let (id, board, _) = judge_match(0, 1, 16.0);
        assert_eq!((id, board), (note::LOSS_WEAKER, -9));
        let (id, board, _) = judge_match(0, 1, -16.0);
        assert_eq!((id, board), (note::LOSS_STRONGER, -3));
        let (id, board, fans) = judge_match(4, 0, 0.0);
        assert_eq!((id, board, fans), (note::BIG_WIN, 7, 8));
    }

    #[test]
    fn doing_what_it_is_worth_keeps_the_confidence() {
        // seven points stronger: about 50% wins, 24% draws, 26% losses in the engine
        let gap = 7.0;
        let drift = 0.50 * judge_match(1, 0, gap).1 as f64 + 0.24 * judge_match(1, 1, gap).1 as f64 + 0.26 * judge_match(0, 1, gap).1 as f64;
        assert!(drift.abs() < 1.0, "{drift}");
    }
}
