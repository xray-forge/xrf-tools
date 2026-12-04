use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::hit::bullet_hit_outcome::BulletHitOutcome;
use crate::target::bullet_target::BulletTarget;

/// A bullet meeting a level face or a body, as `CBulletManager::RegisterEvent` keeps it for `StaticObjectHit` and
/// `DynamicObjectHit`: where and how it met it, the power and impulse it struck with, and what became of it.
#[derive(Clone, Debug, PartialEq)]
pub struct BulletHit {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// The round's ammo section.
  pub ammo: String,
  /// The body part met; `None` for a level face.
  pub target: Option<BulletTarget>,
  pub point: Vec3,
  /// Where the bullet headed meeting the surface, unit length.
  pub direction: Vec3,
  /// A face's front normal, or the way from a bone shape's centre to the point.
  pub normal: Vec3,
  /// The face's or the bone's game material id.
  pub material: u16,
  /// Its power scaled by how much of its speed it kept.
  pub power: f32,
  /// The share of its impulse the speed it lost here gave the surface.
  pub impulse: f32,
  pub armor_piercing: f32,
  pub outcome: BulletHitOutcome,
}
