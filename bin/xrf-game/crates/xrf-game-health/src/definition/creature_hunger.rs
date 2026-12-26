use serde::Serialize;
use xrf_game_definition::Definition;

/// How hunger feeds or starves a creature's health. xray16: `CActorCondition::UpdateSatiety`.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct CreatureHunger {
  /// The health full satiety gives, and none takes.
  #[field(unit = "health a game second")]
  pub health_rate: f32,
  /// The satiety below which hunger takes health rather than gives it.
  #[field(min = 0, max = 1)]
  pub critical: f32,
}

impl CreatureHunger {
  /// Returns the health hunger changes a game second at `satiety`: given above the critical satiety in proportion to
  /// how far above, taken below it in proportion to how far below.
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
