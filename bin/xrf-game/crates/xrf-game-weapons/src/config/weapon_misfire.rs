/// How a firearm jams as it wears, `CWeapon::GetConditionMisfireProbability`: no jam above the start condition, the end
/// probability below the end condition, a straight line between.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeaponMisfire {
  /// Condition where jams begin (`misfire_start_condition`) and where they stop rising (`misfire_end_condition`).
  pub start_condition: f32,
  pub end_condition: f32,
  /// Chance of a jam a shot at either end (`misfire_start_prob`, `misfire_end_prob`).
  pub start_probability: f32,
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
