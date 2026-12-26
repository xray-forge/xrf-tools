use serde::Serialize;
use xrf_game_definition::Definition;

/// Effect of hunger on a creature's health. xray16: `CActorCondition::UpdateSatiety`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureHunger {
  /// Health gained at full satiety, and lost at none.
  #[field(unit = "health a game second")]
  pub health_rate: f32,
  /// Satiety below which hunger takes health instead of giving it.
  #[field(min = 0, max = 1)]
  pub critical: f32,
}

impl CreatureHunger {
  /// Returns the change of health in a game second at `satiety`. The gain above the critical satiety and the loss below
  /// it grow with the distance from it.
  pub fn get_health(&self, satiety: f32) -> f32 {
    let range: f32 = if satiety >= self.critical {
      1.0 - self.critical
    } else {
      self.critical
    };

    if range > 0.0 {
      self.health_rate * (satiety - self.critical) / range
    } else {
      0.0
    }
  }
}
