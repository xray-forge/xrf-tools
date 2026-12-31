use serde::Serialize;
use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::{Definition, DefinitionReference};

/// Fragments of an explosion, which fly off in every direction as bullets do.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ExplosionFragments {
  /// Fragments thrown.
  #[field(min = 1)]
  pub count: u16,
  /// Speed at which each leaves.
  #[field(above = 0, unit = "metres a second")]
  pub speed: f32,
  /// Distance each flies at most.
  #[field(above = 0, unit = "metres")]
  pub range: f32,
  /// Power of a hit at the full speed before the target's protection; 1 is a creature's full health.
  #[field(min = 0)]
  pub power: f32,
  /// Impulse of a hit at the full speed.
  #[field(default = 0.0, min = 0, unit = "newton-seconds")]
  pub impulse: f32,
  /// Piercing strength against armour and material resistance.
  #[field(default = 0.0, min = 0)]
  pub armor_piercing: f32,
  /// Damage type of their hits.
  pub damage_type: DefinitionReference<DamageTypeKind>,
}
