use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// A round leaving a barrel, as `CShootingObject::FireBullet` gets it: where from and toward, the dispersion each of
/// its pellets draws from, and what each carries.
#[derive(Clone, Debug, PartialEq)]
pub struct BulletShot {
  pub weapon: ObjectId,
  pub owner: ObjectId,
  /// The round's ammo section.
  pub ammo: String,
  pub origin: Vec3,
  /// Unit length.
  pub direction: Vec3,
  /// Radians.
  pub dispersion: f32,
  /// Metres a second.
  pub speed: f32,
  pub power: f32,
  pub impulse: f32,
  /// Metres.
  pub range: f32,
  pub armor_piercing: f32,
  pub pellets: u32,
  pub is_ricochet_allowed: bool,
}
