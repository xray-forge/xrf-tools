use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::combat::damage_type_id::DamageTypeId;

/// Hit that something asks a creature to take, without a weapon or a push. It passes the same stages as any other.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct HitRequest {
  /// Object that the hit counts as dealt by.
  #[state(required)]
  pub owner: ObjectId,
  #[state(required)]
  pub damage_type: DamageTypeId,
  pub power: f32,
  pub armor_piercing: f32,
  /// Name of the bone hit, or `None` for a hit on no bone.
  pub bone: Option<String>,
}
