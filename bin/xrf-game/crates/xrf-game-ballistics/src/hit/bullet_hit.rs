use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::hit::bullet_hit_outcome::BulletHitOutcome;
use crate::target::bullet_target::BulletTarget;

/// Bullet meeting a level face or a body, as `CBulletManager::RegisterEvent` records it.
#[derive(Clone, Debug, PartialEq)]
pub struct BulletHit {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// Entity of the round's box.
  pub ammo: EntityName,
  /// Body part hit; `None` for a level face.
  pub target: Option<BulletTarget>,
  pub point: Vec3,
  /// Unit direction of the bullet as it met the surface.
  pub direction: Vec3,
  /// Front normal of a face, or the direction from a bone shape's centre to the point.
  pub normal: Vec3,
  /// Game material id of the face or the bone.
  pub material: u16,
  /// Power scaled by the share of its muzzle speed the bullet had left.
  pub power: f32,
  /// Impulse scaled by that share and by the share of speed lost here.
  pub impulse: f32,
  pub armor_piercing: f32,
  pub outcome: BulletHitOutcome,
}
