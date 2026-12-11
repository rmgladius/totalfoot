// Port of the friendlies: the friendly competition f.a (its free dates f.a.L(ah), the rival's
// answer f.a.a(ah, ah, int, int) with the fee f.a.xY(), the match f.a.b(ah, ah, int, int)) as the
// screen a.h uses them, and the pre-season friendly tournament f.L.a(ArrayList, int, String,
// String, boolean) as the screen a.jH builds it.

use brasfoot_model::ids::{ClubId, MatchId};
use brasfoot_model::saved::{Competition, CompetitionKind};

use crate::Sim;
use crate::stages::StageOptions;

/// `best.a.R`: the calendar days the clubs' friendlies go on.
pub const CLUB_FRIENDLY_DAY: i32 = 100;
/// `best.a.ow`: the friendly tournament's days.
pub const TOURNAMENT_DAY: i32 = 15;

/// `f.a.a(ah, ah, int, int)`: what the rival says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FriendlyAnswer {
    /// 0, "Amistoso recusado"
    Refused,
    /// 1, "Amistoso marcado"
    Accepted,
    /// 2: the rival already plays that day.
    Busy,
    /// 3: it plays for a fee (`f.a.ci`), which the club pays if it agrees.
    Fee(i32),
}

/// The fee by the rival's reputation (`f.a.a`'s three tables): a rival of the same country when
/// the club plays away, then abroad or at home, then abroad at home.
const FEE_SAME_COUNTRY: [i32; 6] = [0, 0, 10000, 50000, 150000, 250000];
const FEE_ABROAD: [i32; 6] = [0, 0, 20000, 80000, 200000, 450000];
const FEE_ABROAD_AT_HOME: [i32; 6] = [0, 0, 30000, 100000, 250000, 500000];

/// The formulas of `a.jH` (`afG`), with their sizes (`afD`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TournamentFormula {
    /// 0, "2 grupos de 4, semi e final"
    TwoGroupsOfFour,
    /// 1, "1 grupo de 4, final"
    OneGroupOfFour,
    /// 2, "1 grupo de 6"
    OneGroupOfSix,
}

impl TournamentFormula {
    pub const ALL: [TournamentFormula; 3] = [TournamentFormula::TwoGroupsOfFour, TournamentFormula::OneGroupOfFour, TournamentFormula::OneGroupOfSix];

    /// `jH.afD`
    pub fn teams(self) -> usize {
        match self {
            TournamentFormula::TwoGroupsOfFour => 8,
            TournamentFormula::OneGroupOfFour => 4,
            TournamentFormula::OneGroupOfSix => 6,
        }
    }

    fn index(self) -> i32 {
        match self {
            TournamentFormula::TwoGroupsOfFour => 0,
            TournamentFormula::OneGroupOfFour => 1,
            TournamentFormula::OneGroupOfSix => 2,
        }
    }
}

impl Sim<'_> {
    /// `f.a.d(ah, int)`: whether the club plays on the day.
    pub fn plays_on(&self, club: ClubId, day: usize) -> bool {
        self.world.game.days[day].matches.iter().any(|&m| {
            let g = self.world.game_match(m);
            g.home == Some(club) || g.away == Some(club)
        })
    }

    /// `f.a.L(ah)`: the friendly days after today the club is free on.
    pub fn friendly_dates(&self, club: ClubId) -> Vec<usize> {
        let today = self.world.today_millis();
        (0..self.world.game.days.len())
            .filter(|&d| self.world.game.days[d].kind == CLUB_FRIENDLY_DAY)
            .filter(|&d| self.world.game.days[d].date > today && !self.plays_on(club, d))
            .collect()
    }

    /// `f.a.a(ah, ah, int, int)`: the rival's answer to the club, playing at home or away, on
    /// the day. A reputation 5 rival plays only bigger clubs, unless paid.
    pub fn friendly_answer(&self, club: ClubId, rival: ClubId, at_home: bool, day: usize) -> FriendlyAnswer {
        if self.plays_on(rival, day) {
            return FriendlyAnswer::Busy;
        }
        let r = self.world.club(rival);
        if r.human {
            return FriendlyAnswer::Accepted;
        }
        let mine = self.world.club(club).reputation;
        let theirs = r.reputation;
        let same_country = self.world.club(club).country == r.country;
        let fee_of = |table: &[i32; 6]| table.get(theirs.max(0) as usize).copied().unwrap_or(0);
        let fee = if !at_home {
            if theirs == 5 && mine < 4 {
                return FriendlyAnswer::Fee(300000);
            }
            if theirs == 5 && mine < 3 {
                return FriendlyAnswer::Refused;
            }
            if theirs == 4 && mine < 2 {
                return FriendlyAnswer::Fee(200000);
            }
            if theirs == 4 && mine <= 1 {
                return FriendlyAnswer::Refused;
            }
            if same_country { fee_of(&FEE_SAME_COUNTRY) } else { fee_of(&FEE_ABROAD) }
        } else {
            if theirs == 5 && mine != 5 {
                return FriendlyAnswer::Refused;
            }
            if theirs == 4 && mine < 2 {
                return FriendlyAnswer::Refused;
            }
            if same_country { fee_of(&FEE_ABROAD) } else { fee_of(&FEE_ABROAD_AT_HOME) }
        };
        if fee > 0 { FriendlyAnswer::Fee(fee) } else { FriendlyAnswer::Accepted }
    }

    /// `a.h.mL()` after a yes to the fee: `ah.w(fee, -1)`.
    pub fn pay_friendly_fee(&mut self, club: ClubId, fee: i32) {
        self.world.club_payment(club, fee, -1);
    }

    /// `f.a.b(ah, ah, int, int)`: the friendly on the day, at the home club's ground. None when
    /// the career has no friendly competition.
    pub fn schedule_friendly(&mut self, club: ClubId, rival: ClubId, at_home: bool, day: usize) -> Option<MatchId> {
        let competition = self.world.game.friendly?;
        let (home, away) = if at_home { (club, rival) } else { (rival, club) };
        Some(self.new_match_in(None, 0, home, away, day, competition, None))
    }

    /// `f.L.a(ArrayList, int, String, String, boolean)`: the friendly tournament with these
    /// clubs, its name and host city, the clubs drawn into the groups when `draw` (else in the
    /// order given, the first four in group A). Its matches go on the tournament's days
    /// (`f.s` with day kind 15).
    pub fn create_friendly_tournament(&mut self, mut clubs: Vec<ClubId>, formula: TournamentFormula, name: &str, city: &str, draw: bool) {
        if clubs.len() != formula.teams() {
            return;
        }
        let cup = match self.world.game.friendly_tournament {
            Some(c) => c,
            None => {
                // new f.L(): F(15, 0), "Torneio Amistoso"
                let id = brasfoot_model::ids::CompetitionId(self.world.competitions.len() as u32);
                self.world.competitions.push(Competition { class: CompetitionKind::FriendlyTournament, kind: TOURNAMENT_DAY, subkind: 0, ..Default::default() });
                self.world.game.friendly_tournament = Some(id);
                id
            }
        };
        let c = self.world.competition_mut(cup);
        c.name = name.to_owned();
        c.text_agn = city.to_owned();
        let groups = if formula.index() == 0 { 2 } else { 1 };
        let knockout_teams = if formula.index() == 2 { 0 } else { 2 };
        let options = StageOptions {
            teams: clubs.len(),
            groups,
            knockout_teams,
            two_rounds: false,
            two_legged_knockout: vec![false; 7],
            ..Default::default()
        };
        if draw {
            // Collections.shuffle(ArrayList): its own Random
            self.runtime.rng.shuffle(&mut clubs);
        }
        let stage = self.new_league_stage(&options, &clubs, 0, TOURNAMENT_DAY, cup, true);
        self.world.stage_mut(stage).name = name.to_owned();
        self.world.competition_mut(cup).main_stage = Some(stage);
    }
}

/// Not in the original: the calendar days of the national teams, when the clubs do not play
/// (`best.a`'s kinds 9, the qualifiers, and 14, the Nations League).
pub const NATIONAL_DAYS: [i32; 2] = [9, 14];
/// Not in the original: the months (0 is January) of the windows a human's national team
/// gets its friendlies in: March and April, June, September, October, November.
const NATIONAL_WINDOWS: [&[i32]; 5] = [&[2, 3], &[5], &[8], &[9], &[10]];
/// How many days before a window's first day its friendlies are set.
const NATIONAL_NOTICE: usize = 30;
/// The friendlies a window gets, and the days at least between them.
const NATIONAL_PER_WINDOW: usize = 2;
const NATIONAL_GAP: usize = 3;
/// The message of a friendly the federation set: its subject (the sender) and its text.
pub const NATIONAL_FRIENDLY_SENDER: i32 = 36;
pub const NATIONAL_FRIENDLY_MESSAGE: i32 = 91;

impl Sim<'_> {
    /// Not in the original: whether the team plays on the day or on one next to it.
    fn busy_around(&self, team: ClubId, day: usize) -> bool {
        let last = self.world.game.days.len().saturating_sub(1);
        (day.saturating_sub(1)..=(day + 1).min(last)).any(|d| self.plays_on(team, d))
    }

    /// Not in the original: the national team days from the day after tomorrow on that the team
    /// is free on, with no match the day before or after.
    pub fn national_friendly_dates(&self, team: ClubId) -> Vec<usize> {
        let today = self.world.game.day.max(0) as usize;
        (today + 2..self.world.game.days.len())
            .filter(|&d| NATIONAL_DAYS.contains(&self.world.game.days[d].kind))
            .filter(|&d| !self.busy_around(team, d))
            .collect()
    }

    /// Not in the original: a national team plays the friendly unless it plays around that day.
    pub fn national_friendly_answer(&self, rival: ClubId, day: usize) -> FriendlyAnswer {
        if self.busy_around(rival, day) { FriendlyAnswer::Busy } else { FriendlyAnswer::Accepted }
    }

    /// Not in the original: a friendly between national teams, at a ground of the home team's
    /// country. None when the career has no friendly competition.
    pub fn schedule_national_friendly(&mut self, team: ClubId, rival: ClubId, at_home: bool, day: usize) -> Option<MatchId> {
        let competition = self.world.game.friendly?;
        let (home, away) = if at_home { (team, rival) } else { (rival, team) };
        let country = self.world.club(home).country;
        let ground = self.any_country(country).and_then(|z| self.national_ground(z, false));
        Some(self.new_match_in(None, 0, home, away, day, competition, ground))
    }

    /// Not in the original, which has no friendlies for national teams: the national team of
    /// each human coach plays two in each window it has no match in, against national teams of
    /// about its level drawn a month before. A friendly gives way to an official match the
    /// draws put on its day later.
    pub(crate) fn national_friendlies(&mut self) {
        if self.world.game.season_over || self.world.game.friendly.is_none() || self.world.game.days.is_empty() {
            return;
        }
        let teams: Vec<(brasfoot_model::ids::CoachId, ClubId)> =
            self.world.game.human_coaches.iter().filter_map(|&c| self.world.coach(c).national_team.map(|t| (c, t))).collect();
        for (coach, team) in teams {
            self.drop_clashing_friendlies(team);
            for months in NATIONAL_WINDOWS {
                self.window_friendlies(coach, team, months);
            }
        }
    }

    /// The friendlies of the team from today on that share their day with another match of it.
    fn drop_clashing_friendlies(&mut self, team: ClubId) {
        let Some(friendly) = self.world.game.friendly else { return };
        let today = self.world.game.day.max(0) as usize;
        for d in today..self.world.game.days.len() {
            let ours: Vec<MatchId> = self.world.game.days[d]
                .matches
                .iter()
                .copied()
                .filter(|&m| {
                    let g = self.world.game_match(m);
                    !g.played && (g.home == Some(team) || g.away == Some(team))
                })
                .collect();
            if ours.len() < 2 {
                continue;
            }
            let official = ours.iter().any(|&m| self.world.game_match(m).competition != Some(friendly));
            // two friendlies on one day keep the first
            let drop: Vec<MatchId> = if official {
                ours.into_iter().filter(|&m| self.world.game_match(m).competition == Some(friendly)).collect()
            } else {
                ours.into_iter().skip(1).collect()
            };
            let day = &mut self.world.game.days[d];
            day.matches.retain(|m| !drop.contains(m));
        }
    }

    fn window_friendlies(&mut self, coach: brasfoot_model::ids::CoachId, team: ClubId, months: &[i32]) {
        let today = self.world.game.day.max(0) as usize;
        let window: Vec<usize> =
            (0..self.world.game.days.len()).filter(|&d| months.contains(&self.runtime.clock.fields(self.world.game.days[d].date).month)).collect();
        let national: Vec<usize> = window.iter().copied().filter(|&d| NATIONAL_DAYS.contains(&self.world.game.days[d].kind)).collect();
        let Some(&first) = national.first() else { return };
        // too early, or the team already plays in the window (an official match or a friendly)
        if first > today + NATIONAL_NOTICE || window.iter().any(|&d| self.plays_on(team, d)) {
            return;
        }
        let mut days: Vec<usize> = Vec::new();
        for d in national {
            if d >= today + 2 && !self.busy_around(team, d) && days.last().is_none_or(|&last| d >= last + NATIONAL_GAP) {
                days.push(d);
                if days.len() == NATIONAL_PER_WINDOW {
                    break;
                }
            }
        }
        let mut rivals: Vec<ClubId> = Vec::new();
        for (i, day) in days.into_iter().enumerate() {
            let Some(rival) = self.friendly_rival(team, day, &rivals) else { continue };
            rivals.push(rival);
            // the first at home, the second away
            let Some(m) = self.schedule_national_friendly(team, rival, i % 2 == 0, day) else { return };
            let message = brasfoot_model::saved::Message {
                sender: NATIONAL_FRIENDLY_SENDER,
                message_id: NATIONAL_FRIENDLY_MESSAGE,
                day: Some(self.world.today_millis()),
                game: Some(m),
                ..Default::default()
            };
            self.world.coach_mut(coach).messages.push(message);
        }
    }

    /// A national team free around the day, with a squad, of about the team's reputation (any
    /// level when none is), not one of `taken` nor a human's.
    fn friendly_rival(&mut self, team: ClubId, day: usize, taken: &[ClubId]) -> Option<ClubId> {
        let mine = self.world.club(team).reputation;
        let all: Vec<ClubId> = self
            .world
            .game
            .countries
            .iter()
            .filter_map(|&k| self.world.country(k).national_team)
            .filter(|&r| r != team && !taken.contains(&r))
            .filter(|&r| {
                let c = self.world.club(r);
                !c.human && c.squad.len() >= crate::national_teams::SQUAD_MIN && !self.busy_around(r, day)
            })
            .collect();
        let close: Vec<ClubId> = all.iter().copied().filter(|&r| (self.world.club(r).reputation - mine).abs() <= 1).collect();
        let pool = if close.is_empty() { all } else { close };
        if pool.is_empty() {
            return None;
        }
        let i = self.runtime.rng.fresh_int(pool.len() as i32) as usize;
        Some(pool[i])
    }
}
