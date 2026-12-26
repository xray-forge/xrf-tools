use serde::Serialize;
use xrf_game_config::ConfigReader;

/// How the actor's body changes over time beyond stamina, from its condition section
/// (`CActorCondition::LoadCondition`): hunger and sobering, each a game second.
/// Defaults are Call of Pripyat's `[actor_condition]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MetabolismConfig {
  /// Satiety lost a game second (`satiety_v`).
  pub satiety_rate: f32,
  /// Alcohol gained a game second (`alcohol_v`), negative as the body sobers.
  pub alcohol_rate: f32,
}

impl Default for MetabolismConfig {
  fn default() -> Self {
    Self {
      satiety_rate: 0.000_016_2,
      alcohol_rate: -0.0003,
    }
  }
}

impl MetabolismConfig {
  /// Reads hunger and sobering from the actor's condition section, each required as X-Ray reads it unconditioned;
  /// a missing or invalid key is an issue and keeps its default.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      satiety_rate: section.require_or("satiety_v", defaults.satiety_rate),
      alcohol_rate: section.require_or("alcohol_v", defaults.alcohol_rate),
    }
  }
}
