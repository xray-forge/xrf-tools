use xrf_game_objects::ObjectId;

use crate::hit::hit_kind::HitKind;

/// A hit a creature takes, `SHit` as `CEntityAlive::Hit` receives it: who struck, on which bone, of what kind, and its
/// power and armour piercing.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatureHit {
  pub target: ObjectId,
  /// The object whose shot or blow it is.
  pub owner: ObjectId,
  /// The struck bone's name in the target's visual; `None` for a hit on no bone (`BI_NONE`).
  pub bone: Option<String>,
  pub kind: HitKind,
  pub power: f32,
  pub armor_piercing: f32,
}
