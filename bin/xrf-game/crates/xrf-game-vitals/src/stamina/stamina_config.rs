use serde::Serialize;
use xrf_game_archive::Archived;

/// Stamina's settings from the actor's condition section (`CActorCondition::LoadCondition`). Powers are shares of full
/// stamina; rates are per game second. Defaults stand in for missing or invalid keys.
#[derive(Clone, Copy, Debug, PartialEq, Archived, Serialize)]
pub struct StaminaConfig {
  /// Spent a second walking (`walk_power`).
  pub walk_power: f32,
  /// Spent a second standing (`stand_power`); negative restores.
  pub stand_power: f32,
  /// Spent by a jump (`jump_power`).
  pub jump_power: f32,
  /// Factor on the walking cost while running (`accel_k`).
  pub run_factor: f32,
  /// Factor on the walking cost while sprinting (`sprint_k`).
  pub sprint_factor: f32,
  /// Restored a second at full satiety (`satiety_power_v`).
  pub satiety_restore: f32,
  /// Added to the walking cost a second at the carry limit, in proportion to the carried share (`walk_weight_power`).
  pub walk_weight_power: f32,
  /// Added to a jump's cost at the carry limit, in proportion to the carried share (`jump_weight_power`).
  pub jump_weight_power: f32,
  /// Factor on the walking weight cost past the carry limit (`overweight_walk_k`).
  pub overweight_walk_factor: f32,
  /// Factor on the jump weight cost past the carry limit (`overweight_jump_k`).
  pub overweight_jump_factor: f32,
  /// Kilograms past which the actor cannot move, before what its outfit, backpack and belt add (`max_walk_weight`).
  pub max_walk_weight: f32,
  /// Below this the actor cannot sprint or jump until over `sprint_end` (`cant_sprint_power_begin`, `_end`).
  pub sprint_begin: f32,
  pub sprint_end: f32,
  /// Below this the actor cannot move until over `walk_end` (`cant_walk_power_begin`, `_end`).
  pub walk_begin: f32,
  pub walk_end: f32,
  /// Below this the actor limps, unable to run, until over `limp_end` (`limping_power_begin`, `_end`).
  pub limp_begin: f32,
  pub limp_end: f32,
}

impl Default for StaminaConfig {
  fn default() -> Self {
    Self {
      walk_power: 0.0002,
      stand_power: -0.005,
      jump_power: 0.018,
      run_factor: 1.3,
      sprint_factor: 4.0,
      satiety_restore: 0.003_25,
      walk_weight_power: 0.0044,
      jump_weight_power: 0.2,
      overweight_walk_factor: 2.5,
      overweight_jump_factor: 1.03,
      max_walk_weight: 100.0,
      sprint_begin: 0.08,
      sprint_end: 0.10,
      walk_begin: 0.0015,
      walk_end: 0.007,
      limp_begin: 0.18,
      limp_end: 0.29,
    }
  }
}
