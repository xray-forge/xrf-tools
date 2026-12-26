use serde::Serialize;

use crate::read::paths::game_creature_path::GameCreaturePath;
use crate::read::paths::game_creature_path_state::GameCreaturePathState;

/// Creatures on their way to a goal: counts by state, the queue of path searches, and the nearest to the player,
/// nearest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreaturePathsReport {
  pub walking: usize,
  /// Creatures held by a hit.
  pub held: usize,
  pub searching: usize,
  pub blocked: usize,
  pub arrived: usize,
  pub failed: usize,
  /// Creatures giving way to another, also counted by their state.
  pub giving_way: usize,
  /// Legs of ways waiting for their search.
  pub waiting_legs: usize,
  /// Ticks the oldest waiting leg has waited; 0 with none.
  pub longest_wait_ticks: u64,
  pub nearest: Vec<GameCreaturePath>,
}

impl GameCreaturePathsReport {
  /// Adds a creature in `state` to the counts.
  pub(crate) fn count(&mut self, state: GameCreaturePathState) {
    *match state {
      GameCreaturePathState::Walking => &mut self.walking,
      GameCreaturePathState::Held => &mut self.held,
      GameCreaturePathState::Searching => &mut self.searching,
      GameCreaturePathState::Blocked => &mut self.blocked,
      GameCreaturePathState::Arrived => &mut self.arrived,
      GameCreaturePathState::Failed => &mut self.failed,
    } += 1;
  }

  /// Returns the number of creatures in `state`.
  pub fn get_count(&self, state: GameCreaturePathState) -> usize {
    match state {
      GameCreaturePathState::Walking => self.walking,
      GameCreaturePathState::Held => self.held,
      GameCreaturePathState::Searching => self.searching,
      GameCreaturePathState::Blocked => self.blocked,
      GameCreaturePathState::Arrived => self.arrived,
      GameCreaturePathState::Failed => self.failed,
    }
  }

  /// Describes the counts and the search queue.
  pub fn describe(&self) -> Vec<String> {
    let counts: Vec<String> = GameCreaturePathState::ALL
      .into_iter()
      .map(|state| format!("{} {}", self.get_count(state), state.get_name()))
      .collect();

    vec![
      counts.join(", "),
      format!("{} making way for another", self.giving_way),
      if self.waiting_legs == 0 {
        String::from("no search waiting")
      } else {
        format!(
          "{} searches waiting, the longest for {} ticks",
          self.waiting_legs, self.longest_wait_ticks
        )
      },
    ]
  }
}
