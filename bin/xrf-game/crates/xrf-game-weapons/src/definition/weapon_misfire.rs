use serde::Serialize;
use xrf_game_definition::Definition;

/// Jamming of a firearm as it wears. The chance is none above the start condition, the end probability below the end
/// condition, and linear between them. xray16: `CWeapon::GetConditionMisfireProbability`.
#[derive(Clone, Copy, Debug, Default, Definition, PartialEq, Serialize)]
pub struct WeaponMisfire {
  /// Condition at which jams begin.
  #[field(above = 0, max = 1)]
  pub start_condition: f32,
  /// Condition at which the chance stops rising.
  #[field(default = 0.0, min = 0, max = 1)]
  pub end_condition: f32,
  /// Chance that a shot jams at the start condition. A negative value makes jams begin at a lower condition.
  #[field(default = 0.0, max = 1)]
  pub start_probability: f32,
  /// Chance that a shot jams at the end condition and below.
  #[field(max = 1)]
  pub end_probability: f32,
}

impl WeaponMisfire {
  /// Returns the chance, from 0 to 1, that a shot at `condition` jams.
  pub fn get_probability(&self, condition: f32) -> f32 {
    let probability: f32 = if condition > self.start_condition {
      0.0
    } else if condition < self.end_condition {
      self.end_probability
    } else {
      // X-Ray divides by the start condition where the start and the end are equal, which would leave a span of zero.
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
