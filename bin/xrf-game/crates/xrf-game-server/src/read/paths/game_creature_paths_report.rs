use serde::Serialize;

use crate::read::paths::game_creature_path::GameCreaturePath;
use crate::read::paths::game_creature_path_state::GameCreaturePathState;

/// Creatures sent somewhere on the level: how many get on how, how far searching their ways is behind, and the ones
/// nearest the player, nearest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreaturePathsReport {
  pub walking: usize,
  /// Creatures a hit holds.
  pub held: usize,
  pub searching: usize,
  pub blocked: usize,
  pub arrived: usize,
  pub failed: usize,
  /// Creatures making way for another, whatever they are counted as above.
  pub giving_way: usize,
  /// Legs of ways waiting to be searched.
  pub waiting_legs: usize,
  /// Ticks the leg waiting the longest has waited; 0 with none.
  pub longest_wait_ticks: u64,
  pub nearest: Vec<GameCreaturePath>,
}

impl GameCreaturePathsReport {
  /// Counts one more creature in `state`.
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

  /// Returns how many creatures are in `state`.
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

  /// Describes the counts and the search queue, as the panel says them.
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
