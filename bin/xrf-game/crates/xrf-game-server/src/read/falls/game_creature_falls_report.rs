use serde::Serialize;

use crate::read::falls::game_creature_fall::GameCreatureFall;
use crate::read::falls::game_creature_fall_state::GameCreatureFallState;

/// Online creatures off their feet or worn down by hits: counts by state, and the nearest to the player, nearest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCreatureFallsReport {
  pub falling: usize,
  pub lying: usize,
  pub pinned: usize,
  pub rising: usize,
  pub staggering: usize,
  pub worn: usize,
  pub dead: usize,
  /// Ragdoll parts falling now.
  pub falling_parts: usize,
  /// Maximum ragdoll parts falling at once; past it no other creature is knocked down.
  pub most_falling_parts: usize,
  pub nearest: Vec<GameCreatureFall>,
}

impl GameCreatureFallsReport {
  /// Adds a creature in `state` to the counts.
  pub(crate) fn count(&mut self, state: GameCreatureFallState) {
    *match state {
      GameCreatureFallState::Falling => &mut self.falling,
      GameCreatureFallState::Lying => &mut self.lying,
      GameCreatureFallState::Pinned => &mut self.pinned,
      GameCreatureFallState::Rising => &mut self.rising,
      GameCreatureFallState::Staggering => &mut self.staggering,
      GameCreatureFallState::Worn => &mut self.worn,
      GameCreatureFallState::Dead => &mut self.dead,
    } += 1;
  }

  /// Returns the number of creatures in `state`.
  pub fn get_count(&self, state: GameCreatureFallState) -> usize {
    match state {
      GameCreatureFallState::Falling => self.falling,
      GameCreatureFallState::Lying => self.lying,
      GameCreatureFallState::Pinned => self.pinned,
      GameCreatureFallState::Rising => self.rising,
      GameCreatureFallState::Staggering => self.staggering,
      GameCreatureFallState::Worn => self.worn,
      GameCreatureFallState::Dead => self.dead,
    }
  }

  /// Describes the counts and the budget.
  pub fn describe(&self) -> Vec<String> {
    let counts: Vec<String> = GameCreatureFallState::ALL
      .into_iter()
      .map(|state| format!("{} {}", self.get_count(state), state.get_name()))
      .collect();

    vec![
      counts.join(", "),
      format!(
        "{} of {} ragdoll parts falling",
        self.falling_parts, self.most_falling_parts
      ),
    ]
  }
}
