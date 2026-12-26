use serde::Serialize;
use xrf_game_definition::Definition;

/// Three bands of piercing that weigh a bullet, in place of a single limit at the armour. Both numbers also change what
/// a bullet past the armour keeps.
#[derive(Clone, Copy, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorPiercingBands {
  /// Share of the armour that a bullet must pierce to be more than stopped short. It must pierce the armour divided by
  /// this share to be past the armour. xray16: `fire_wound_param_2`.
  #[field(above = 0)]
  pub margin: f32,
  /// Share of `hit_fraction` that a bullet stopped short keeps. xray16: `fire_wound_param_1`.
  #[field(above = 0)]
  pub stopped_factor: f32,
}
