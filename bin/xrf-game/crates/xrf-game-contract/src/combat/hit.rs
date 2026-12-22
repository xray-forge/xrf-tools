use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::combat::hit_kind::HitKind;

/// A hit a creature takes, `SHit` as `CEntityAlive::Hit` receives it: who struck, with which weapon, on which bone, of
/// what kind, its power and armour piercing, and how hard and which way it pushes.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
  pub target: ObjectId,
  /// The object whose shot or blow it is (`SHit::whoID`).
  pub owner: ObjectId,
  /// The weapon that struck (`SHit::weaponID`); `None` for a blow of no weapon, as a fall.
  pub weapon: Option<ObjectId>,
  /// The struck bone's name in the target's visual; `None` for a hit on no bone (`BI_NONE`).
  pub bone: Option<String>,
  pub kind: HitKind,
  pub power: f32,
  pub armor_piercing: f32,
  /// Which way it pushes in engine space, unit length (`SHit::dir`); zero for one that pushes nowhere.
  pub direction: Vec3,
  /// Impulse in N·s it pushes with (`SHit::impulse`).
  pub impulse: f32,
}
