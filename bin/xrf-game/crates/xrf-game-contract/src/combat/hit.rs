use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::combat::damage_type_id::DamageTypeId;

/// Hit that a creature takes, X-Ray's `SHit` as `CEntityAlive::Hit` receives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
  pub target: ObjectId,
  /// Object that fired the shot or struck the blow (`SHit::whoID`).
  pub owner: ObjectId,
  /// Weapon that struck (`SHit::weaponID`), or `None` for a hit without one, such as a fall.
  pub weapon: Option<ObjectId>,
  /// Name of the bone that was hit in the target's visual, or `None` for a hit on no bone (`BI_NONE`).
  pub bone: Option<String>,
  /// Damage type (`SHit::hit_type`), which says what weakens the hit and what it does.
  pub damage_type: DamageTypeId,
  pub power: f32,
  pub armor_piercing: f32,
  /// Direction of the push in engine space, of unit length (`SHit::dir`), or zero for no push.
  pub direction: Vec3,
  /// Impulse of the push in N·s (`SHit::impulse`).
  pub impulse: f32,
}
