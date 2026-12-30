use xrf_game_contract::DamageTypeKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::creature::creature_body_kind::CreatureBodyKind;

/// Body that creatures of a sort stand and are thrown in: an upright capsule and its mass, from the first `ph_box` of
/// X-Ray's `CPHSimpleCharacter`.
#[derive(Clone, Debug, Definition, PartialEq)]
#[definition(kind = CreatureBodyKind)]
pub struct CreatureBodyDefinition {
  /// Height, at least twice the radius.
  #[field(above = 0, unit = "metres")]
  pub height: f32,
  /// Half the width.
  #[field(above = 0, unit = "metres")]
  pub radius: f32,
  /// Height of the capsule's middle over the feet; half the height by default, so the body stands on them.
  #[field(min = 0, unit = "metres")]
  pub center_height: Option<f32>,
  /// Mass of the body.
  #[field(above = 0, unit = "kilograms")]
  pub mass: f32,
  /// Least speed a blast must give the body to knock it down.
  #[field(default = 0.8, min = 0, unit = "metres a second")]
  pub knockdown_speed: f32,
  /// Factor on the impulse of the hit that kills the creature.
  #[field(default = 6.0, min = 0)]
  pub killing_impulse_factor: f32,
  /// Damage type of a landing too hard for the body; without it, no landing hurts.
  pub crash_damage_type: Option<DefinitionReference<DamageTypeKind>>,
  /// Damage type of such a landing on ground that hurts by itself, such as burning ground; by default, that of any
  /// other landing.
  pub injurious_crash_damage_type: Option<DefinitionReference<DamageTypeKind>>,
}
