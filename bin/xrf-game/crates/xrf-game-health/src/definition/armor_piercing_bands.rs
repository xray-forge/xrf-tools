use serde::Serialize;
use xrf_game_definition::Definition;

/// How a bullet is weighed by three bands of piercing rather than by whether it passes the armour. Both numbers shape
/// what a bullet past the armour keeps too.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorPiercingBands {
  /// The share of the armour a bullet must pierce to be more than stopped short; the armour over it is what a bullet
  /// must pierce to be past the armour. xray16: `fire_wound_param_2`.
  #[field(above = 0)]
  pub margin: f32,
  /// The share of `hit_fraction` a bullet stopped short keeps. xray16: `fire_wound_param_1`.
  #[field(above = 0)]
  pub stopped_factor: f32,
}
