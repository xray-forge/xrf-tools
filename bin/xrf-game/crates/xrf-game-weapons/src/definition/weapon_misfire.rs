use serde::Serialize;
use xrf_game_definition::Definition;

/// How a firearm jams as it wears: no jam above the start condition, the end probability below the end condition, a
/// straight line between. xray16: `CWeapon::GetConditionMisfireProbability`.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponMisfire {
  /// The condition jams begin at.
  #[field(above = 0, max = 1)]
  pub start_condition: f32,
  /// The condition they stop rising at.
  #[field(default = 0.0, min = 0, max = 1)]
  pub end_condition: f32,
  /// The chance a shot jams where they begin; below 0, they begin only further down the line.
  #[field(default = 0.0, max = 1)]
  pub start_probability: f32,
  /// The chance a shot jams where they stop rising.
  #[field(max = 1)]
  pub end_probability: f32,
}

impl WeaponMisfire {
  /// The chance a shot at `condition` jams, from 0 to 1.
  pub fn get_probability(&self, condition: f32) -> f32 {
    let probability: f32 = if condition > self.start_condition {
      0.0
    } else if condition < self.end_condition {
      self.end_probability
    } else {
      // An equal start and end would divide by nothing: the start condition stands in for the span, as X-Ray has it.
      let span: f32 = if self.start_condition == self.end_condition {
        self.start_condition
      } else {
        self.start_condition - self.end_condition
      };

      self.start_probability
        + (self.start_condition - condition) * (self.end_probability - self.start_probability) / span
    };

    probability.clamp(0.0, 1.0)
  }
}
