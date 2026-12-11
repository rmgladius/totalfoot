// Port of the national teams' squads and coaches: ag.jP(), Z.z(boolean), Z.ji(), Z.g(al) and
// Z.f(al).

use std::cmp::Ordering;

use brasfoot_model::ids::{ClubId, CoachId, CountryId, PlayerId};
use brasfoot_model::mods::NationalCover;
use brasfoot_model::world::World;

use crate::Sim;

/// `Z.hF`: strength, then the stars first.
fn by_strength_then_star(world: &World, a: PlayerId, b: PlayerId) -> Ordering {
    let (pa, pb) = (world.player(a), world.player(b));
    pb.strength.cmp(&pa.strength).then(pb.star.cmp(&pa.star))
}

/// `h.a.abe` (`h.y`): position, style, then strength and the stars first.
fn by_position(world: &World, a: PlayerId, b: PlayerId) -> Ordering {
    let (pa, pb) = (world.player(a), world.player(b));
    pa.position
        .cmp(&pb.position)
        .then(pa.style.cmp(&pb.style))
        .then(pb.strength.cmp(&pa.strength))
        .then(pb.star.cmp(&pa.star))
}

/// Not in the original: the most players a human national team calls up by hand, as many as
/// `Z.z` calls up, and the fewest it keeps.
pub const SQUAD_MAX: usize = 23;
pub const SQUAD_MIN: usize = 16;

/// The players a country's national team may call up (`Z.z`'s list): those of its nationality
/// at a club and the made-up ones.
pub fn eligible_players(world: &World, country: CountryId) -> Vec<PlayerId> {
    let id = world.country(country).country;
    let mut candidates: Vec<PlayerId> = world.game.players.iter().copied().filter(|&p| world.player(p).country == id && world.player(p).club.is_some()).collect();
    candidates.extend(world.game.generated_players.iter().copied().filter(|&p| world.player(p).country == id));
    candidates
}

/// Not in the original: the players of a national team's squad injured today that no one
/// called up over the limit covers yet.
pub fn uncovered_injured(world: &World, team: ClubId) -> Vec<PlayerId> {
    let today = world.today_millis();
    world
        .club(team)
        .squad
        .iter()
        .copied()
        .filter(|&p| world.player(p).is_injured(today) && !world.mods.national_covers.iter().any(|c| c.team == team && c.injured == p))
        .collect()
}

/// Not in the original: the cover of a national team's player called up over the limit, if `p`
/// is one.
pub fn cover_of(world: &World, team: ClubId, p: PlayerId) -> Option<&NationalCover> {
    world.mods.national_covers.iter().find(|c| c.team == team && c.cover == p)
}

/// Not in the original: how many players a national team has over the limit, for its injured.
pub fn covers(world: &World, team: ClubId) -> usize {
    world.mods.national_covers.iter().filter(|c| c.team == team).count()
}

/// Not in the original: whether the human coach may call up one more, over the limit for one of
/// his injured when the squad is full.
pub fn has_place(world: &World, team: ClubId) -> bool {
    world.club(team).squad.len() < SQUAD_MAX || !uncovered_injured(world, team).is_empty()
}

/// Not in the original: the human coach calls a player up to his national team; with the squad
/// full, he covers one of the injured until he is back. False when he may not: another
/// nationality, already called up or a full squad without an injured to cover.
pub fn call_up_player(world: &mut World, team: ClubId, p: PlayerId) -> bool {
    let country = world.club(team).country;
    let Some(c) = world.game.countries.iter().copied().find(|&c| world.country(c).national_team == Some(team)) else { return false };
    let squad = &world.club(team).squad;
    // not in the original: the squad stays as confirmed while the team plays a tournament
    if crate::national_job::squad_locked(world, team).is_some() {
        return false;
    }
    if !world.club(team).human || !has_place(world, team) || squad.contains(&p) || world.player(p).country != country || !eligible_players(world, c).contains(&p) {
        return false;
    }
    if squad.len() >= SQUAD_MAX
        && let Some(&injured) = uncovered_injured(world, team).first()
    {
        world.mods.national_covers.push(NationalCover { team, injured, cover: p, back: false });
    }
    join_squad(world, team, p);
    true
}

fn join_squad(world: &mut World, team: ClubId, p: PlayerId) {
    let mut squad = world.club(team).squad.clone();
    squad.push(p);
    squad.sort_by(|&a, &b| by_position(world, a, b));
    world.club_mut(team).squad = squad;
}

/// A player leaves a national team's squad. The captain and the takers who leave are forgotten
/// (`ah.kd()` and the others) and picked again on the line-up screen; a cover he was or had ends.
fn leave_squad(world: &mut World, team: ClubId, p: PlayerId) {
    world.mods.national_covers.retain(|c| !(c.team == team && (c.cover == p || c.injured == p)));
    let t = world.club_mut(team);
    t.squad.retain(|&x| x != p);
    for role in [&mut t.captain, &mut t.penalty_taker, &mut t.free_kick_taker, &mut t.corner_taker] {
        if *role == Some(p) {
            *role = None;
        }
    }
}

/// Not in the original: the human coach drops a player from his national team. False when the
/// squad would be too short.
pub fn drop_player(world: &mut World, team: ClubId, p: PlayerId) -> bool {
    let t = world.club(team);
    if !t.human || t.squad.len() <= SQUAD_MIN || !t.squad.contains(&p) || crate::national_job::squad_locked(world, team).is_some() {
        return false;
    }
    leave_squad(world, team, p);
    true
}

/// Not in the original: whether keeping the cover of `injured`, now back, leaves the squad over
/// the limit, so that someone must go.
pub fn keeping_needs_a_drop(world: &World, team: ClubId, injured: PlayerId) -> bool {
    let others = world.mods.national_covers.iter().filter(|c| c.team == team && c.injured != injured).count();
    world.club(team).squad.len() > SQUAD_MAX + others
}

/// Not in the original: the human coach's answer once `injured` is back: keep his cover or
/// not, and who goes when keeping him leaves the squad over the limit. False when the answer
/// does not fit (no one going when someone must).
pub fn answer_cover(world: &mut World, team: ClubId, injured: PlayerId, keep: bool, leaving: Option<PlayerId>) -> bool {
    let Some(i) = world.mods.national_covers.iter().position(|c| c.team == team && c.injured == injured) else { return false };
    let cover = world.mods.national_covers[i].cover;
    if !keep {
        leave_squad(world, team, cover);
        return true;
    }
    if keeping_needs_a_drop(world, team, injured) {
        let Some(out) = leaving.filter(|p| world.club(team).squad.contains(p)) else { return false };
        world.mods.national_covers.remove(i);
        leave_squad(world, team, out);
    } else {
        world.mods.national_covers.remove(i);
    }
    true
}

impl Sim<'_> {
    /// Not in the original: the national teams' injured, at each match day. An AI team calls up
    /// the best free player of the position for each of them, over the limit; when one is back
    /// it keeps the better ones of the position and lets the weakest go. The human coach calls
    /// one up himself ([`call_up_player`]) and is asked when the injured one is back
    /// (`NationalCover::back`, [`answer_cover`]).
    pub(crate) fn national_covers(&mut self) {
        let today = self.world.today_millis();
        let world = &*self.world;
        let kept: Vec<NationalCover> = world
            .mods
            .national_covers
            .iter()
            .filter(|c| {
                let squad = &world.club(c.team).squad;
                squad.contains(&c.injured) && squad.contains(&c.cover)
            })
            .cloned()
            .collect();
        self.world.mods.national_covers = kept;
        for i in (0..self.world.mods.national_covers.len()).rev() {
            let c = self.world.mods.national_covers[i].clone();
            if self.world.player(c.injured).is_injured(today) {
                continue;
            }
            if self.world.club(c.team).human {
                // not in the original: the question waits until the tournament is over
                if crate::national_job::squad_locked(self.world, c.team).is_none() {
                    self.world.mods.national_covers[i].back = true;
                }
                continue;
            }
            self.world.mods.national_covers.remove(i);
            let position = self.world.player(c.cover).position;
            let world = &*self.world;
            let other_cover = |p: PlayerId| world.mods.national_covers.iter().any(|o| o.team == c.team && o.cover == p);
            let weakest = world
                .club(c.team)
                .squad
                .iter()
                .copied()
                .filter(|&p| world.player(p).position == position && !world.player(p).is_injured(today) && !other_cover(p))
                .max_by(|&a, &b| by_strength_then_star(world, a, b));
            if let Some(out) = weakest {
                leave_squad(self.world, c.team, out);
            }
        }
        for country in self.world.game.countries.clone() {
            let Some(team) = self.world.country(country).national_team else { continue };
            if self.world.club(team).human {
                continue;
            }
            for injured in uncovered_injured(self.world, team) {
                let position = self.world.player(injured).position;
                let world = &*self.world;
                let squad = &world.club(team).squad;
                let best = eligible_players(world, country)
                    .into_iter()
                    .filter(|&p| world.player(p).position == position && !world.player(p).is_injured(today) && !squad.contains(&p))
                    .min_by(|&a, &b| by_strength_then_star(world, a, b));
                if let Some(cover) = best {
                    self.world.mods.national_covers.push(NationalCover { team, injured, cover, back: false });
                    join_squad(self.world, team, cover);
                }
            }
        }
    }

    /// `ag.jP()`: each national team calls up its squad. Not in the original: a human one too,
    /// since the screen where he calls up by hand is not ported; he then changes it with
    /// [`call_up_player`] and [`drop_player`].
    pub(crate) fn national_squads(&mut self) {
        for country in self.world.game.countries.clone() {
            if self.world.country(country).national_team.is_some() {
                self.call_up(country, false);
            }
        }
    }

    /// `Z.z(boolean)`: the national team's squad of the country's best players by place on the
    /// pitch (3 keepers; 4 full-backs, 4 centre-backs, 5 midfielders, 4 forwards and 3 more
    /// midfielders by side and style), filled by position when there are fewer than 23; with
    /// `new_coach`, or without one, an AI team gets a coach.
    pub(crate) fn call_up(&mut self, country: CountryId, new_coach: bool) {
        self.runtime.checkpoint("best.Z.z(Z)V");
        let team = self.world.country(country).national_team.expect("Z.jo() makes the national team first");
        self.world.club_mut(team).squad.clear();
        self.world.mods.national_covers.retain(|c| c.team != team);
        if (new_coach || self.world.club(team).coach.is_none())
            && !self.world.club(team).human
            && let Some(coach) = self.national_coach_candidate(country)
        {
            self.appoint_national_coach(country, coach);
        }
        let c = self.world.country(country);
        if !c.flag_hz && !self.enough_players(country) {
            let (id, level) = (c.country, c.level);
            self.made_up_players(id, level);
        }
        let mut candidates = eligible_players(self.world, country);
        candidates.sort_by(|&a, &b| by_strength_then_star(self.world, a, b));
        let mut total = [3, 4, 4, 5, 4, 3];
        let mut left = [0, 2, 2, 2, 2, 2];
        let mut right = [0, 2, 2, 3, 2, 1];
        let mut squad: Vec<PlayerId> = Vec::new();
        for &p in &candidates {
            let pl = self.world.player(p);
            let (pos, side, style) = (pl.position, pl.side, pl.style);
            // the counters of the place the player would fill, as the original checks them
            let place: Option<(&mut [i32; 6], usize, usize)> = if pos == 0 {
                if total[0] > 0 {
                    squad.push(p);
                    total[0] -= 1;
                }
                None
            } else if pos >= 3 || side != 0 {
                if pos < 3 && side == 1 {
                    Some((&mut right, pos as usize, pos as usize))
                } else if pos == 3 && side == 0 && style == 1 {
                    Some((&mut left, 3, 3))
                } else if pos == 3 && side == 1 && style == 1 {
                    Some((&mut right, 3, 3))
                } else if pos == 3 && side == 0 && style == 0 {
                    Some((&mut left, 5, 5))
                } else if pos == 3 && side == 1 && style == 0 {
                    Some((&mut right, 5, 5))
                } else if pos == 4 && side == 0 {
                    Some((&mut left, 4, 4))
                } else if pos == 4 && side == 1 {
                    Some((&mut right, 4, 4))
                } else {
                    None
                }
            } else {
                Some((&mut left, pos as usize, pos as usize))
            };
            if let Some((counter, i, t)) = place
                && counter[i] > 0
            {
                squad.push(p);
                counter[i] -= 1;
                total[t] -= 1;
            }
        }
        if candidates.len() < 23 {
            for (i, &left) in total.iter().enumerate() {
                let pos = if i < 5 { i as i32 } else { 3 };
                if left > 0 {
                    for &p in &candidates {
                        if self.world.player(p).position == pos && !squad.contains(&p) {
                            squad.push(p);
                        }
                    }
                }
            }
            for &p in &candidates {
                if !squad.contains(&p) {
                    squad.push(p);
                }
            }
        }
        squad.sort_by(|&a, &b| by_position(self.world, a, b));
        let t = self.world.club_mut(team);
        t.squad = squad;
        t.corner_taker = None;
        t.free_kick_taker = None;
        crate::human::lineup::pick_penalty_taker(self.world, team);
        crate::human::lineup::pick_captain(self.world, team);
    }

    /// `Z.jo()`: the country's national team, made on first use: the country's name, level and
    /// reputation by level (`Z.jt()`), the next club number and its flag's colors.
    pub(crate) fn national_team(&mut self, country: CountryId) -> ClubId {
        if let Some(team) = self.world.country(country).national_team {
            return team;
        }
        let c = self.world.country(country);
        let id = c.country;
        let level = c.level;
        // Z.jt()
        // ah.setNivel(int)
        let level = if (1..=25).contains(&level) { level } else { 10 };
        let reputation = match c.level {
            20.. => 5,
            19 => 4,
            17 | 18 => 3,
            15 | 16 => 2,
            _ => 1,
        };
        let info = brasfoot_model::countries::country(id).expect("a country of the game");
        let hex = |rgb: [u8; 3]| format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
        // ah's field initialiser: hr = new Random().nextInt(1000) + 1
        let tiebreak = self.runtime.rng.fresh_int(1000) + 1;
        let team = brasfoot_model::saved::Club {
            name: c.text_hb.clone(),
            team_file_id: -1,
            country: id,
            state: -1,
            level,
            reputation,
            tiebreak_number: tiebreak,
            id: self.world.game.next_club_id,
            // d(jB()) the second color, c(jC()) the first
            color1: hex(brasfoot_model::countries::flag_color(info.color_table2)),
            color2: hex(brasfoot_model::countries::flag_color(info.color_table1)),
            ..Default::default()
        };
        self.world.game.next_club_id += 1;
        let team_id = ClubId(self.world.clubs.len() as u32);
        self.world.clubs.push(team);
        self.world.country_mut(country).national_team = Some(team_id);
        team_id
    }

    /// `Z.jk()`: sixteen outfield players and two keepers of the country.
    fn enough_players(&self, country: CountryId) -> bool {
        let id = self.world.country(country).country;
        let (mut outfield, mut keepers) = (0, 0);
        for &p in self.world.game.players.iter().chain(&self.world.game.generated_players) {
            let pl = self.world.player(p);
            if pl.country == id {
                if pl.position == 0 {
                    keepers += 1;
                } else {
                    outfield += 1;
                }
            }
        }
        outfield >= 16 && keepers >= 2
    }

    /// `Z.ji()`: an AI coach without a national team: of the country with reputation 5, then 4,
    /// then any with 5, any with 4, the country's with 3 and any with 3.
    fn national_coach_candidate(&self, country: CountryId) -> Option<CoachId> {
        let id = self.world.country(country).country;
        let mut lists: [Vec<CoachId>; 6] = Default::default();
        for &c in &self.world.game.coaches {
            let coach = self.world.coach(c);
            if coach.human || coach.national_team.is_some() {
                continue;
            }
            let own = coach.country == id;
            match coach.reputation {
                5 if own => lists[0].push(c),
                4 if own => lists[1].push(c),
                3 if own => lists[4].push(c),
                _ => {}
            }
            match coach.reputation {
                5 => lists[2].push(c),
                4 => lists[3].push(c),
                3 => lists[5].push(c),
                _ => {}
            }
        }
        lists.iter().find_map(|l| l.first().copied())
    }

    /// `Z.g(al)`: the coach takes the national team, leaving the one he had (`Z.f(al)`); the
    /// team's last coach goes.
    fn appoint_national_coach(&mut self, country: CountryId, coach: CoachId) {
        let team = self.world.country(country).national_team.expect("the country's national team");
        if let Some(old) = self.world.club(team).coach {
            self.world.coach_mut(old).national_team = None;
        }
        if self.world.coach(coach).national_team.is_some() {
            self.release_national_coach(coach);
        }
        self.set_team_coach(team, Some(coach));
        self.world.coach_mut(coach).national_team = Some(team);
        self.world.club_mut(team).human = self.world.coach(coach).human;
    }

    /// `ah.h(al)`
    fn set_team_coach(&mut self, team: ClubId, coach: Option<CoachId>) {
        self.world.club_mut(team).coach = coach;
    }

    /// `Z.f(al)`: the coach leaves his national team, which gets another (picked before he
    /// goes) and calls up again.
    fn release_national_coach(&mut self, coach: CoachId) {
        let team = self.world.coach(coach).national_team.expect("the coach has a national team");
        let id = self.world.club(team).country;
        let Some(other) = self.any_country(id) else { return };
        let next = self.national_coach_candidate(other);
        self.world.coach_mut(coach).national_team = None;
        let other_team = self.world.country(other).national_team.expect("Z.jo()");
        self.set_team_coach(other_team, None);
        self.world.club_mut(other_team).human = false;
        if let Some(next) = next {
            self.appoint_national_coach(other, next);
        }
        self.call_up(other, false);
    }

    /// `best.a.b(boolean)`: with every national team, the human coaches without one (all of
    /// them with `all`) see the national teams' offers (`ay.a(al, boolean)`) and may take one
    /// (`a.gO.rT()`: `Z.g(al)`).
    pub(crate) fn national_team_offers_to_humans(&mut self, all: bool) {
        if !self.world.game.plays_all_national_teams {
            return;
        }
        for coach in self.world.game.human_coaches.clone() {
            let c = self.world.coach(coach);
            if !c.human || (!all && c.national_team.is_some()) {
                continue;
            }
            let offers = self.national_team_offers(coach);
            // f.bD() (transient, false here) would skip the screen
            if offers.is_empty() {
                continue;
            }
            let pick = self.ask(|h, w| h.national_team_offer(w, coach, &offers));
            if let Some(team) = pick
                && offers.contains(&team)
            {
                let id = self.world.club(team).country;
                if let Some(country) = self.any_country(id) {
                    self.appoint_national_coach(country, coach);
                }
            } else if self.world.coach(coach).human {
                // not in the original: no answer now, the main screen's window answers later
                // (`take_national_team`); a newer offer replaces one not answered
                self.world.mods.national_offer = Some(brasfoot_model::mods::NationalOffer { coach, teams: offers });
            }
        }
    }

    /// Not in the original, the answer of the offer screen given after the day: the human coach
    /// takes one of the national teams that offered him the job, as `Z.g(al)` does, while it
    /// still has an AI coach. False when it does not.
    pub fn take_national_team(&mut self, coach: CoachId, team: ClubId) -> bool {
        self.world.mods.national_offer = None;
        if self.world.club(team).human || !self.world.coach(coach).human {
            return false;
        }
        let id = self.world.club(team).country;
        let Some(country) = self.any_country(id) else { return false };
        if self.world.country(country).national_team != Some(team) {
            return false;
        }
        self.appoint_national_coach(country, coach);
        // not in the original: the federation and the fans start halfway confident
        self.world.mods.national_jobs.retain(|j| j.coach != coach && j.team != team);
        self.world.mods.national_jobs.push(brasfoot_model::mods::NationalJob::new(coach, team));
        true
    }

    /// Not in the original: the human coach leaves his national team, which gets an AI coach
    /// and calls up its squad again (`Z.f(al)`).
    pub fn leave_national_team(&mut self, coach: CoachId) {
        if self.world.coach(coach).national_team.is_some() {
            self.release_national_coach(coach);
        }
        self.world.mods.national_jobs.retain(|j| j.coach != coach);
    }

    /// `ay.a(al, boolean)`: the AI national teams of the job market's countries, shuffled; by
    /// the coach's reputation (or his club's, if higher) a few of each reputation, the
    /// confederations in turn and at most one from Oceania; the country of the first human
    /// coach's nationality takes the last place when it is small or he coaches a big club.
    fn national_team_offers(&mut self, coach: CoachId) -> Vec<ClubId> {
        const WANTED: [[i32; 5]; 6] = [[2, 1, 1, 1, 1], [2, 2, 1, 1, 1], [3, 2, 2, 1, 1], [4, 3, 2, 2, 1], [5, 4, 5, 3, 2], [5, 4, 4, 3, 2]];
        const CONFEDERATIONS: [i32; 6] = [0, 1, 3, 2, 4, 5];
        let mut teams: Vec<ClubId> = Vec::new();
        // not in the original: with no national draw this season the job market has no
        // country, and no national team would ever offer; then every country is on it
        let mut market = self.world.job_market.countries.clone();
        if market.is_empty() {
            market = self.world.game.countries.iter().map(|&c| self.world.country(c).country).collect();
        }
        for &id in &market {
            if let Some(country) = self.any_country(id)
                && let Some(t) = self.world.country(country).national_team
                && !self.world.club(t).human
            {
                teams.push(t);
            }
        }
        self.runtime.rng.shuffle(&mut teams);
        // Not in the original, where the coach's reputation (or his club's, when higher) picks
        // them: the national teams near his place in the coach ranking, from enough points
        if self.world.coach(coach).human {
            return crate::coach_rank::offers(self.world, coach, &teams);
        }
        let mut offers: Vec<ClubId> = Vec::new();
        if teams.is_empty() {
            return offers;
        }
        let confederation = |sim: &Self, t: ClubId| brasfoot_model::countries::confederation(sim.world.club(t).country);
        let mut reputation = self.world.coach(coach).reputation;
        if let Some(club) = self.coach_club(coach)
            && self.world.club(club).reputation > reputation
        {
            reputation = self.world.club(club).reputation;
        }
        let wanted = WANTED[reputation.clamp(0, 5) as usize];
        let mut oceania = false;
        for _ in 0..2 {
            let mut turn = 0;
            for &rep in &wanted {
                if rep < 1 {
                    continue;
                }
                for &t in &teams {
                    if self.world.club(t).reputation == rep && confederation(self, t) == CONFEDERATIONS[turn] && !offers.contains(&t) {
                        if CONFEDERATIONS[turn] == 5 && !oceania {
                            offers.push(t);
                            oceania = true;
                        } else if CONFEDERATIONS[turn] != 5 {
                            offers.push(t);
                        }
                        turn = if turn + 1 < CONFEDERATIONS.len() { turn + 1 } else { 0 };
                        break;
                    }
                }
            }
            if offers.len() < wanted.len() {
                for &rep in &wanted {
                    if rep >= 1 && offers.len() < wanted.len() {
                        for &t in &teams {
                            if self.world.club(t).reputation == rep && !offers.contains(&t) {
                                if confederation(self, t) == 5 && !oceania {
                                    offers.push(t);
                                    oceania = true;
                                    break;
                                }
                                if confederation(self, t) != 5 {
                                    offers.push(t);
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }
        // c.a.SR.M().get(0): the first human coach's nationality
        if let Some(&first) = self.world.game.human_coaches.first() {
            let nationality = self.world.coach(first).country;
            if nationality >= 0 {
                let first_club = self.coach_club(first);
                let mut own = None;
                let mut take = false;
                for &t in &teams {
                    if self.world.club(t).country == nationality && !self.world.club(t).human && !offers.contains(&t) {
                        own = Some(t);
                        if self.world.club(t).level < 18 || first_club.is_some_and(|c| self.world.club(c).reputation >= 3) {
                            take = true;
                        }
                    }
                }
                if take && let Some(t) = own {
                    if offers.is_empty() {
                        offers.push(t);
                    } else {
                        let last = offers.len() - 1;
                        offers[last] = t;
                    }
                }
            }
        }
        offers
    }
}
