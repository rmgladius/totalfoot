//! Not in the original: the stars lift their line in the human's teams (his club, and the
//! national team he coaches). Each player on the pitch gets value points for every star of his
//! position on the pitch with him, his own included: one for a silver star, two for a star,
//! three for a world-class one. A star who goes off, sent off or substituted, stops counting.
//! The AI's teams get nothing.

use brasfoot_model::ids::{MatchId, PlayerId};
use brasfoot_model::player::StarLevel;
use brasfoot_model::saved::Player;
use brasfoot_model::world::World;

/// What a player's star is worth to his line: three for a world-class one, two for a star, one
/// for a silver one.
pub fn weight(player: &Player) -> i32 {
    match player.star_level() {
        StarLevel::WorldClass => 3,
        StarLevel::Star => 2,
        StarLevel::Silver => 1,
        StarLevel::None => 0,
    }
}

/// The bonus of `player` with `others` (him among them): the stars of his position, in value
/// points.
pub fn bonus_among(world: &World, others: &[PlayerId], player: PlayerId) -> i32 {
    let position = world.player(player).position;
    others.iter().map(|&q| world.player(q)).filter(|q| q.position == position).map(weight).sum()
}

/// The bonus of a player on the pitch of a match, in value points: none off the pitch or for
/// the AI's teams.
pub fn match_bonus(world: &World, game_match: MatchId, player: PlayerId) -> i32 {
    let g = world.game_match(game_match);
    let (team, pitch) = if g.home_played.contains(&player) {
        (g.home, &g.home_played)
    } else if g.away_played.contains(&player) {
        (g.away, &g.away_played)
    } else {
        return 0;
    };
    if !team.is_some_and(|c| world.club(c).human) {
        return 0;
    }
    bonus_among(world, pitch, player)
}

/// The bonus the squad list shows for a human club's player: every star of his position in
/// the squad, as if they all played.
pub fn squad_bonus(world: &World, player: PlayerId) -> i32 {
    let Some(club) = world.player(player).club else { return 0 };
    let c = world.club(club);
    if !c.human || !c.squad.contains(&player) {
        return 0;
    }
    bonus_among(world, &c.squad, player)
}

#[cfg(test)]
mod tests {
    use super::*;
    use brasfoot_model::ids::ClubId;
    use brasfoot_model::saved::{Club, Match};

    /// A world with a human club (0) and an AI club (1) in a match, `stars` giving each
    /// player's position, star and world class.
    fn world(stars: &[(i32, bool, bool, usize)]) -> (World, MatchId) {
        world_with_silver(stars, &[])
    }

    fn world_with_silver(stars: &[(i32, bool, bool, usize)], silver: &[usize]) -> (World, MatchId) {
        let mut world = World::default();
        for club in 0..2 {
            let mut c = Club::default();
            c.human = club == 0;
            world.clubs.push(c);
        }
        let mut m = Match::default();
        m.home = Some(ClubId(0));
        m.away = Some(ClubId(1));
        for (i, &(position, star, world_class, club)) in stars.iter().enumerate() {
            let mut p = Player::default();
            p.position = position;
            p.star = star;
            p.world_class = world_class;
            p.silver_star = silver.contains(&i);
            p.club = Some(ClubId(club as u32));
            world.players.push(p);
            let id = PlayerId(i as u32);
            world.clubs[club].squad.push(id);
            if club == 0 { m.home_played.push(id) } else { m.away_played.push(id) }
        }
        world.matches.push(m);
        (world, MatchId(0))
    }

    #[test]
    fn a_line_gets_one_point_for_a_silver_star_two_for_a_star_three_for_a_world_class_one() {
        // forwards: a star, a world-class one, a plain one, a silver one; a midfielder with a star
        let (world, m) = world_with_silver(&[(4, true, false, 0), (4, true, true, 0), (4, false, false, 0), (3, true, false, 0), (4, false, false, 0)], &[4]);
        assert_eq!(match_bonus(&world, m, PlayerId(2)), 6);
        assert_eq!(match_bonus(&world, m, PlayerId(0)), 6);
        assert_eq!(match_bonus(&world, m, PlayerId(3)), 2);
    }

    #[test]
    fn the_ai_and_the_players_off_the_pitch_get_nothing() {
        let (mut world, m) = world(&[(4, true, false, 0), (4, false, false, 0), (4, true, true, 1), (4, false, false, 1)]);
        assert_eq!(match_bonus(&world, m, PlayerId(3)), 0);
        // the star goes off: his line loses him
        world.matches[0].home_played.retain(|&p| p != PlayerId(0));
        assert_eq!(match_bonus(&world, m, PlayerId(1)), 0);
        assert_eq!(squad_bonus(&world, PlayerId(1)), 2);
    }

    #[test]
    fn a_place_in_a_later_season_lifts_the_star() {
        let mut p = Player::default();
        p.earn_star(StarLevel::Silver, 3);
        p.earn_star(StarLevel::Silver, 3);
        assert_eq!(p.star_level(), StarLevel::Silver);
        p.earn_star(StarLevel::Silver, 4);
        assert_eq!(p.star_level(), StarLevel::Star);
        p.earn_star(StarLevel::Silver, 5);
        assert_eq!(p.star_level(), StarLevel::Star);
        p.earn_star(StarLevel::Star, 5);
        assert_eq!(p.star_level(), StarLevel::WorldClass);
        let mut q = Player::default();
        q.earn_star(StarLevel::Silver, 3);
        q.earn_star(StarLevel::Star, 3);
        q.earn_star(StarLevel::Star, 3);
        assert_eq!(q.star_level(), StarLevel::Star);
    }
}
