use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::hit::bullet_hit_outcome::BulletHitOutcome;

/// A bullet meeting a level face, as `CBulletManager::RegisterEvent` keeps it for `StaticObjectHit`: where and how it
/// met it, the power and impulse it struck with, and what became of it.
#[derive(Clone, Debug, PartialEq)]
pub struct BulletHit {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// The round's ammo section.
  pub ammo: String,
  pub point: Vec3,
  /// Where the bullet headed meeting the face, unit length.
  pub direction: Vec3,
  /// The face's front normal.
  pub normal: Vec3,
  /// The face's game material id.
  pub material: u16,
  /// Its power scaled by how much of its speed it kept.
  pub power: f32,
  /// The share of its impulse the speed it lost here gave the face.
  pub impulse: f32,
  pub armor_piercing: f32,
  pub outcome: BulletHitOutcome,
}
