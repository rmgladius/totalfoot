//! Not in the original: the training load of the human club's week (light, moderate or heavy).
//! Light rests more and grows the players slower; heavy rests less, grows them faster and may
//! injure the tired (`energy::training_injury_chance`). With the assistant deciding, he trains
//! light in a week of two matches or more, moderately when the regulars are tired and heavy
//! otherwise. The AI trains moderately.

use brasfoot_engine::energy;
use brasfoot_model::ids::ClubId;
use brasfoot_model::mods::TrainingLoad;
use brasfoot_model::saved::Message;
use brasfoot_model::world::World;

use crate::Sim;

/// The sender of the note of an injury in training.
pub const TRAINING_SENDER: i32 = 39;
/// The regulars (the strongest of the squad) whose energy the assistant looks at.
const REGULARS: usize = 14;
/// Under this average energy of the regulars the assistant does not train heavy.
const TIRED_BELOW: f64 = 80.0;
/// The days out of a training injury: from 3, up to 7 more.
const INJURY_DAYS: i64 = 3;
const INJURY_SPREAD: f64 = 8.0;

/// The assistant's load for the week starting today: light with two matches or more in it,
/// moderate when the regulars are tired, heavy otherwise.
pub fn assistant_load(world: &World, club: ClubId) -> TrainingLoad {
    const DAY: i64 = 86_400_000;
    let today = world.game.day.max(0) as usize;
    let Some(now) = world.game.days.get(today).map(|d| d.date) else { return TrainingLoad::Moderate };
    let matches = world.game.days[today..]
        .iter()
        .take_while(|d| d.date < now + 7 * DAY)
        .flat_map(|d| d.matches.iter())
        .filter(|&&m| {
            let g = world.game_match(m);
            g.home == Some(club) || g.away == Some(club)
        })
        .count();
    if matches >= 2 {
        return TrainingLoad::Light;
    }
    let mut squad: Vec<(i32, i32)> = world.club(club).squad.iter().map(|&p| (world.player(p).strength, world.player(p).fitness)).collect();
    squad.sort_by(|a, b| b.0.cmp(&a.0));
    squad.truncate(REGULARS);
    let average = if squad.is_empty() { 100.0 } else { squad.iter().map(|s| s.1 as f64).sum::<f64>() / squad.len() as f64 };
    if average < TIRED_BELOW { TrainingLoad::Moderate } else { TrainingLoad::Heavy }
}

impl Sim<'_> {
    /// Each Sunday, after the players grew with the week's load: the tired of a heavy week may
    /// get injured, and the next week's load is picked.
    pub(crate) fn end_training_week(&mut self) {
        let Some(club) = energy::staff_club(self.world).filter(|&c| self.world.club(c).human) else { return };
        if self.world.mods.training_week_load == TrainingLoad::Heavy {
            self.training_injuries(club);
        }
        self.world.mods.training_week_load = if self.world.club(club).auto_training { assistant_load(self.world, club) } else { self.world.mods.training_load };
    }

    /// After a week of heavy training: whoever trained under 50 of energy may get injured, by
    /// age, drawn apart from the game's sequence. The coach hears of each.
    fn training_injuries(&mut self, club: ClubId) {
        let today = self.world.today_millis();
        let season = self.world.season().max(0) as u64;
        let day = self.world.game.day.max(0) as u64;
        let coach = self.world.club(club).coach.filter(|&c| self.world.coach(c).human);
        for p in self.world.club(club).squad.clone() {
            let player = self.world.player(p);
            if player.fitness >= energy::TRAINING_INJURY_BELOW || player.is_injured(today) {
                continue;
            }
            if energy::unit(&[3, season, day, p.0 as u64]) >= energy::training_injury_chance(player.age) {
                continue;
            }
            let days = INJURY_DAYS + (energy::unit(&[4, season, day, p.0 as u64]) * INJURY_SPREAD) as i64;
            self.world.player_mut(p).injured_until = today + days * 86_400_000;
            brasfoot_engine::events::record_season(self.world, p, brasfoot_engine::events::record::INJURY, club, 0.0, None);
            if let Some(coach) = coach {
                let name = self.world.player(p).name.clone();
                let message = Message { sender: TRAINING_SENDER, message_id: 1, text1: name, value_sc: days as i32, day: Some(today), ..Default::default() };
                self.world.coach_mut(coach).messages.push(message);
            }
        }
    }
}
