use xrf_game_definition::Definition;

use crate::definition::fire_mode::FireMode;

/// Fire rate and fire modes of a weapon.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponFire {
  /// Rate of fire.
  #[field(above = 0, unit = "rounds a minute")]
  pub rate: f32,
  /// Rate of fire of a burst of two or more. Defaults to `rate`.
  #[field(above = 0, unit = "rounds a minute")]
  pub burst_rate: Option<f32>,
  /// Fire modes the weapon switches between. A number is a burst of that many shots. A new weapon starts in the last
  /// one, and a weapon without modes is automatic.
  pub modes: Vec<FireMode>,
  /// Whether automatic fire starts at the burst rate, for one shot less than the longest burst.
  #[field(default = false)]
  pub is_burst_rate_first: bool,
}
