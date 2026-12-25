use xrf_game_definition::Definition;

use crate::definition::fire_mode::FireMode;

/// How fast a weapon fires, and how many shots a pull of the trigger gives.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponFire {
  /// How fast it fires.
  #[field(above = 0, unit = "rounds a minute")]
  pub rate: f32,
  /// How fast a burst of two or more goes; without it, at `rate`.
  #[field(above = 0, unit = "rounds a minute")]
  pub burst_rate: Option<f32>,
  /// The modes it switches between, a number being a burst of that many shots. A new weapon is in the last; without
  /// any, it is automatic.
  pub modes: Vec<FireMode>,
  /// Whether the first shots of automatic fire, as many as its longest burst less one, go at the burst's rate.
  #[field(default = false)]
  pub is_burst_rate_first: bool,
}
