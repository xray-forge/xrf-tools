use serde::Serialize;
use xrf_game_config::ConfigReader;

/// How hunger feeds or starves the actor's health, as `CActorCondition::LoadCondition` reads it. X-Ray reads these keys
/// for the actor alone: the stalker and monster condition sections that also hold them never use them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CreatureHunger {
  /// Health a game second hunger gives at full satiety and takes at none (`satiety_health_v`).
  pub health_rate: f32,
  /// Satiety below which hunger takes health rather than gives it (`satiety_critical`), held from 0 to 1.
  pub critical: f32,
}

impl CreatureHunger {
  /// Reads the actor's condition section, both keys required as `r_float` requires them.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    Self {
      health_rate: section.require_or("satiety_health_v", 0.0),
      critical: section.require_or("satiety_critical", 0.0_f32).clamp(0.0, 1.0),
    }
  }

  /// Returns the health hunger changes a game second at `satiety` (`CActorCondition::UpdateSatiety`): given above the
  /// critical satiety in proportion to how far above, taken below it in proportion to how far below.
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
