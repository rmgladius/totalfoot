//! Not in the original: the awards of the best centre-back, full-back and midfielder, of the
//! world and of each first division. The Ballon d'Or's score leans on goals; these weigh what
//! each place does: a centre-back's tackles and matches without conceding, a full-back's
//! tackles and assists, a midfielder's goals and assists with his tackles. Each counts with the
//! average rating, as the Ballon d'Or does. Also where a ball won back goes, in the match.

use brasfoot_model::ids::{MatchId, PlayerId};
use brasfoot_model::player::{attribute, position};
use brasfoot_model::world::World;

use crate::tables::SLOT_ROLE;

/// The places the awards are for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    CentreBack,
    FullBack,
    Midfielder,
}

impl Role {
    pub const ALL: [Role; 3] = [Role::CentreBack, Role::FullBack, Role::Midfielder];

    /// The role of a player's position, if one of the awards is for it.
    pub fn of(position: i32) -> Option<Role> {
        match position {
            position::CENTRE_BACK => Some(Role::CentreBack),
            position::FULL_BACK => Some(Role::FullBack),
            position::MIDFIELDER => Some(Role::Midfielder),
            _ => None,
        }
    }

    pub fn position(self) -> i32 {
        match self {
            Role::CentreBack => position::CENTRE_BACK,
            Role::FullBack => position::FULL_BACK,
            Role::Midfielder => position::MIDFIELDER,
        }
    }
}

/// A player's numbers in a season.
#[derive(Clone, Copy, Debug, Default)]
pub struct Numbers {
    pub games: i32,
    pub goals: i32,
    pub assists: i32,
    pub tackles: i32,
    pub clean_sheets: i32,
    pub red_cards: i32,
    /// The average rating.
    pub rating: f64,
}

/// What each number is worth in the score of each role: tackles, matches without conceding,
/// goals, assists. A season of a good side's starter at the back makes about 100 tackles and 25
/// matches without conceding (25 points each); a full-back's assists are few, so each is worth
/// more; a midfielder's goals and assists weigh as much as a holding one's tackles.
const WEIGHTS: [[f64; 4]; 3] = [
    // centre-back
    [0.25, 1.0, 0.45, 0.45],
    // full-back
    [0.25, 0.5, 0.45, 1.5],
    // midfielder
    [0.08, 0.0, 1.0, 1.0],
];
const RED_CARD: f64 = 3.0;

/// The score of a season in a role, from the average rating (as the Ballon d'Or counts it) and
/// what the role does.
pub fn score(role: Role, n: &Numbers) -> f64 {
    let rating = (n.rating - 5.5) * 22.0;
    let w = WEIGHTS[Role::ALL.iter().position(|&r| r == role).unwrap_or(0)];
    let place = n.tackles as f64 * w[0] + n.clean_sheets as f64 * w[1] + n.goals as f64 * w[2] + n.assists as f64 * w[3];
    rating + place - n.red_cards as f64 * RED_CARD
}

/// Who of `side_players` won the ball back: a player of the line where the attack stopped (the
/// defence when the rival's attack failed, the midfield when the rival lost there), more likely
/// the better he defends. The pick comes from the match, the minute and the side, apart from
/// the match's own random numbers, so that the simulation runs as before.
pub fn tackler(world: &World, side_players: &[PlayerId], at_the_back: bool, m: MatchId, tick: i32, side: usize) -> Option<PlayerId> {
    let weights: Vec<(PlayerId, u64)> = side_players
        .iter()
        .filter_map(|&p| {
            let x = world.player(p);
            let role = SLOT_ROLE.get(usize::try_from(x.slot).ok()?)?[0];
            let holding = (11..=13).contains(&x.slot);
            let share: u64 = if at_the_back {
                match role {
                    position::CENTRE_BACK => 10,
                    position::FULL_BACK => 8,
                    position::MIDFIELDER if holding => 4,
                    position::MIDFIELDER => 1,
                    _ => 0,
                }
            } else {
                match role {
                    position::MIDFIELDER if holding => 10,
                    position::MIDFIELDER => 7,
                    position::FULL_BACK => 5,
                    position::CENTRE_BACK => 2,
                    position::FORWARD => 1,
                    _ => 0,
                }
            };
            let skill = if world.game.individual_skills { x.attributes[attribute::DEFENDING] } else { x.strength };
            (share > 0).then_some((p, share * skill.clamp(5, 100) as u64))
        })
        .collect();
    let total: u64 = weights.iter().map(|w| w.1).sum();
    if total == 0 {
        return None;
    }
    let seed = ((m.0 as u64) << 32) ^ ((tick as u64) << 2) ^ side as u64 ^ ((world.game.day.max(0) as u64) << 48);
    let mut draw = mix(seed) % total;
    for (p, w) in weights {
        if draw < w {
            return Some(p);
        }
        draw -= w;
    }
    None
}

/// SplitMix64.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_role_scores_what_it_does() {
        let base = Numbers { games: 38, rating: 6.5, ..Default::default() };
        let wall = Numbers { tackles: 150, clean_sheets: 15, ..base };
        let quiet = Numbers { tackles: 60, clean_sheets: 5, ..base };
        assert!(score(Role::CentreBack, &wall) > score(Role::CentreBack, &quiet) + 20.0);
        let crosser = Numbers { tackles: 90, assists: 10, ..base };
        assert!(score(Role::FullBack, &crosser) > score(Role::FullBack, &Numbers { tackles: 90, ..base }) + 5.0);
        let sent_off = Numbers { red_cards: 2, ..wall };
        assert!(score(Role::CentreBack, &sent_off) < score(Role::CentreBack, &wall));
    }
}
