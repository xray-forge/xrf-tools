use serde::Serialize;
use xrf_game_serialization::StateSerialize;

/// Stamina settings from the actor's condition section (`CActorCondition::LoadCondition`). Powers are shares of full
/// stamina, and rates are per game second. Missing or invalid keys keep the defaults.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize, Serialize)]
pub struct StaminaConfig {
  /// Cost of a second of walking (`walk_power`).
  pub walk_power: f32,
  /// Cost of a second of standing (`stand_power`). A negative value restores stamina.
  pub stand_power: f32,
  /// Cost of a jump (`jump_power`).
  pub jump_power: f32,
  /// Factor on the walking cost while running (`accel_k`).
  pub run_factor: f32,
  /// Factor on the walking cost while sprinting (`sprint_k`).
  pub sprint_factor: f32,
  /// Stamina restored in a second at full satiety (`satiety_power_v`).
  pub satiety_restore: f32,
  /// Cost added to a second of walking at the carry limit, in proportion to the carried share (`walk_weight_power`).
  pub walk_weight_power: f32,
  /// Cost added to a jump at the carry limit, in proportion to the carried share (`jump_weight_power`).
  pub jump_weight_power: f32,
  /// Factor on the added walking cost past the carry limit (`overweight_walk_k`).
  pub overweight_walk_factor: f32,
  /// Factor on the added jump cost past the carry limit (`overweight_jump_k`).
  pub overweight_jump_factor: f32,
  /// Weight in kilograms above which the actor cannot move, before its outfit, backpack and belt add to it
  /// (`max_walk_weight`).
  pub max_walk_weight: f32,
  /// Stamina below which the actor cannot sprint or jump until it is above `sprint_end` (`cant_sprint_power_begin`,
  /// `_end`).
  pub sprint_begin: f32,
  pub sprint_end: f32,
  /// Stamina below which the actor cannot move until it is above `walk_end` (`cant_walk_power_begin`, `_end`).
  pub walk_begin: f32,
  pub walk_end: f32,
  /// Stamina below which the actor limps and cannot run until it is above `limp_end` (`limping_power_begin`, `_end`).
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
