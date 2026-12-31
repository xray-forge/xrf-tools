use serde::Serialize;
use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Blast wave of an explosion.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ExplosionBlast {
  /// Distance it reaches.
  #[field(above = 0, unit = "metres")]
  pub radius: f32,
  /// Power of its hits at the centre before the target's protection; 1 is a creature's full health.
  #[field(min = 0)]
  pub power: f32,
  /// Impulse of its push at the centre.
  #[field(default = 0.0, min = 0, unit = "newton-seconds")]
  pub impulse: f32,
  /// Upward length added to the unit direction away from the blast, by which it throws bodies up.
  #[field(default = 0.0)]
  pub up_throw: f32,
  /// Damage type of its hits.
  pub damage_type: DefinitionReference<DamageTypeKind>,
}
