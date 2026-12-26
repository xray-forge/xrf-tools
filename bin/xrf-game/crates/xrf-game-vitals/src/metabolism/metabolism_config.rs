use serde::Serialize;
use xrf_game_config::ConfigReader;

/// Rates of hunger and sobering from the actor's condition section (`CActorCondition::LoadCondition`), each in a game
/// second. The defaults are Call of Pripyat's `[actor_condition]`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MetabolismConfig {
  /// Satiety lost in a game second (`satiety_v`).
  pub satiety_rate: f32,
  /// Alcohol gained in a game second (`alcohol_v`). It is negative while the body sobers.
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
  /// Reads the rates from the actor's condition section. Both keys are required, as in X-Ray. A missing or invalid key
  /// adds an issue and keeps its default.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      satiety_rate: section.require_or("satiety_v", defaults.satiety_rate),
      alcohol_rate: section.require_or("alcohol_v", defaults.alcohol_rate),
    }
  }
}
