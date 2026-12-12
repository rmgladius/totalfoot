//! The whole game state: the root object of the original save (`c.a.SR`, [`Game`]), the second
//! root (`c.a.afQ`, [`CoachJobMarket`]) and one arena per shared class, indexed by the ids of
//! [`crate::ids`].

use serde::{Deserialize, Serialize};

use crate::ids::*;
use crate::saved::*;

/// Not in the original: the share of a competition prize the automatic coach takes away when
/// he coached every match of it.
pub const AUTO_COACH_PRIZE_CUT: f64 = 0.25;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub game: Game,
    pub job_market: CoachJobMarket,
    pub players: Vec<Player>,
    pub clubs: Vec<Club>,
    pub coaches: Vec<Coach>,
    pub stadiums: Vec<Stadium>,
    pub matches: Vec<Match>,
    pub competitions: Vec<Competition>,
    pub stages: Vec<Stage>,
    pub countries: Vec<Country>,
    pub state_leagues: Vec<StateLeague>,
    /// What the mod systems keep beside the save.
    #[serde(default)]
    pub mods: crate::mods::ModState,
}

macro_rules! arena_access {
    ($($get:ident, $get_mut:ident, $field:ident, $id:ident, $ty:ident);* $(;)?) => {
        impl World {$(
            pub fn $get(&self, id: $id) -> &$ty {
                &self.$field[id.index()]
            }

            pub fn $get_mut(&mut self, id: $id) -> &mut $ty {
                &mut self.$field[id.index()]
            }
        )*}
    };
}

arena_access!(
    player, player_mut, players, PlayerId, Player;
    club, club_mut, clubs, ClubId, Club;
    coach, coach_mut, coaches, CoachId, Coach;
    stadium, stadium_mut, stadiums, StadiumId, Stadium;
    game_match, game_match_mut, matches, MatchId, Match;
    competition, competition_mut, competitions, CompetitionId, Competition;
    stage, stage_mut, stages, StageId, Stage;
    country, country_mut, countries, CountryId, Country;
    state_league, state_league_mut, state_leagues, StateLeagueId, StateLeague;
);

/// Not in the original: a name the database brought with the wiki's markup after it ("Zé Luiz
/// [[Ficheiro:Farm-Fresh award star silver 2.png"), cut down to the name.
pub fn clean_name(name: &str) -> &str {
    let end = ["[[", "{{", "<ref", "<br"].iter().filter_map(|m| name.find(m)).min().unwrap_or(name.len());
    name[..end].trim_end()
}

impl World {
    /// Not in the original: [`clean_name`] on the names of a save made before the database was
    /// fixed, players and coaches and the copies the history keeps. True when one changed.
    pub fn clean_names(&mut self) -> bool {
        fn clean(name: &mut String) -> bool {
            let kept = clean_name(name).len();
            let changed = kept != name.len();
            name.truncate(kept);
            changed
        }
        let mut changed = false;
        let awards = &mut self.mods.awards;
        let names = self.players.iter_mut().map(|p| &mut p.name)
            .chain(self.coaches.iter_mut().map(|c| &mut c.name))
            .chain(self.game.retired_idols.iter_mut().map(|i| &mut i.name))
            .chain(awards.awards.iter_mut().map(|a| &mut a.name))
            .chain(awards.careers.iter_mut().map(|c| &mut c.name))
            .chain(awards.records.iter_mut().map(|r| &mut r.name))
            .chain(awards.idols.iter_mut().map(|i| &mut i.name))
            .chain(self.mods.gems.iter_mut().map(|g| &mut g.name))
            .chain(self.mods.youth_league.stats.iter_mut().map(|s| &mut s.name));
        for name in names {
            changed |= clean(name);
        }
        changed
    }

    /// `c.a.SR.bb()`: the date of the current calendar day (epoch millis).
    pub fn today_millis(&self) -> i64 {
        self.game.days.get(self.game.day.max(0) as usize).map(|d| d.date).unwrap_or(0)
    }

    /// `c.a.SR.H()`: the season index, 1 in the first season.
    pub fn season(&self) -> i32 {
        self.game.season
    }

    /// Not in the original: a competition prize of `club` with the automatic coach's share off.
    /// A human club in a career that lets the automatic coach be used loses
    /// [`AUTO_COACH_PRIZE_CUT`] of it by the share of its matches of the competition this
    /// season the automatic coach coached.
    pub fn auto_coach_prize(&self, club: ClubId, competition: Option<CompetitionId>, amount: i64) -> i64 {
        if !self.club(club).human || !self.mods.auto_coach_allowed {
            return amount;
        }
        let Some(c) = competition else { return amount };
        let season = self.season();
        let Some(e) = self.mods.auto_coach_games.iter().find(|e| e.competition == c && e.season == season).filter(|e| e.games > 0) else { return amount };
        let share = (e.automatic as f64 / e.games as f64).clamp(0.0, 1.0);
        (amount as f64 * (1.0 - AUTO_COACH_PRIZE_CUT * share)).round() as i64
    }

    /// `c.a.SR.x(int)`: the club with a game id, among the clubs, then the national teams.
    pub fn club_by_game_id(&self, game_id: i32) -> Option<ClubId> {
        if let Some(&c) = self.game.clubs.iter().find(|&&c| self.club(c).id == game_id) {
            return Some(c);
        }
        self.game.countries.iter().filter_map(|&k| self.country(k).national_team).find(|&c| self.club(c).id == game_id)
    }

    /// `ah.kK()`: the wages of the squad and the youth squad.
    pub fn club_wages(&self, club: ClubId) -> i64 {
        let c = self.club(club);
        c.squad.iter().chain(&c.youth_squad).map(|&p| self.player(p).salary as i64).sum()
    }

    /// `c.a.SR.y(int)`: the coach with a game id.
    pub fn coach_by_game_id(&self, game_id: i32) -> Option<CoachId> {
        self.coaches.iter().position(|c| c.id == game_id).map(|i| CoachId(i as u32))
    }

    /// `ah.v(int, int)`: club income, into the cash and, for a human club, its finances by kind.
    /// The counters are Java ints and wrap on overflow as the original's do.
    pub fn club_income(&mut self, club: ClubId, amount: i32, kind: i32) {
        let c = self.club_mut(club);
        c.cash += amount as i64;
        if c.human {
            let f = &mut c.finances;
            match kind {
                1 => f.income_transfers += amount as i64,
                3 => f.income_type3 = f.income_type3.wrapping_add(amount),
                5 => f.income_type5 = f.income_type5.wrapping_add(amount),
                6 => f.income_type6 = f.income_type6.wrapping_add(amount),
                9 => f.income_type9 = f.income_type9.wrapping_add(amount),
                _ => {}
            }
        }
    }

    /// Income. With the smart AI an AI club's economy fortune takes it too, since its cash is
    /// rewritten from the fortune on every tick.
    pub fn club_earning(&mut self, club: ClubId, amount: i32, kind: i32) {
        self.club_income(club, amount, kind);
        let c = self.club(club);
        if self.mods.smart_ai && !c.human {
            let id = c.id;
            if let Some(e) = self.mods.economy.as_mut().and_then(|e| e.club_mut(id)) {
                e.fortune += amount as i64;
            }
        }
    }

    /// Wages. With the smart AI an AI club's economy fortune pays them too.
    pub fn club_spending(&mut self, club: ClubId, amount: i64) {
        self.club_expense(club, amount);
        let c = self.club(club);
        if self.mods.smart_ai && !c.human {
            let id = c.id;
            if let Some(e) = self.mods.economy.as_mut().and_then(|e| e.club_mut(id)) {
                e.fortune -= amount;
            }
        }
    }

    /// `ah.w(int, int)`: a payment; a human club's finances count it by kind (`C.i(int, int)`).
    pub fn club_payment(&mut self, club: ClubId, amount: i32, kind: i32) {
        let c = self.club_mut(club);
        c.cash -= amount as i64;
        if c.human {
            let f = &mut c.finances;
            match kind {
                1 => f.expense_transfers += amount as i64,
                4 => f.expense_type4 = f.expense_type4.wrapping_add(amount),
                7 => f.expense_type7 = f.expense_type7.wrapping_add(amount),
                8 => f.expense_type8 = f.expense_type8.wrapping_add(amount),
                _ => f.expense_other = f.expense_other.wrapping_add(amount),
            }
        }
    }

    /// `ah.f(long)`: an expense; a human club's finances count it as wages (`C.b(long)`).
    pub fn club_expense(&mut self, club: ClubId, amount: i64) {
        let c = self.club_mut(club);
        c.cash -= amount;
        if c.human {
            c.finances.expense_salaries += amount;
        }
    }
}


#[cfg(test)]
mod clean_name_tests {
    use super::clean_name;

    #[test]
    fn the_wiki_markup_goes() {
        assert_eq!(clean_name("Zé Luiz [[Ficheiro:Farm-Fresh award star silver 2.png"), "Zé Luiz");
        assert_eq!(clean_name("Thyerry {{bandeira|BRA}}"), "Thyerry");
        assert_eq!(clean_name("Léo Renz"), "Léo Renz");
    }
}
