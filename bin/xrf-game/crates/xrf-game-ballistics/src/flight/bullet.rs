use xrf_game_archive::Archived;
use xrf_game_contract::Shot;
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::flight::bullet_density::BulletDensity;
use crate::flight::bullet_trajectory::BulletTrajectory;

/// A bullet in flight (`SBullet`): where it stands and heads on its trajectory, how fast, how far it flew of its
/// range, and what it carries into what it meets.
#[derive(Clone, Debug, PartialEq, Archived)]
pub struct Bullet {
  #[archived(required)]
  pub weapon: ObjectId,
  #[archived(required)]
  pub owner: ObjectId,
  /// The round's ammo section.
  pub ammo: String,
  pub position: Vec3,
  /// Unit length.
  pub direction: Vec3,
  /// Metres a second.
  pub speed: f32,
  /// Speed it left the barrel at, which its hit power scales by.
  pub max_speed: f32,
  pub trajectory: BulletTrajectory,
  /// Seconds since its trajectory last started.
  pub life_time: f32,
  /// Metres flown, and the most it flies.
  pub distance: f32,
  pub max_distance: f32,
  pub power: f32,
  pub impulse: f32,
  pub armor_piercing: f32,
  /// Whether it may still ricochet, once at most, and whether it did on its last trace.
  pub is_ricochet_allowed: bool,
  pub has_ricocheted: bool,
  /// The material it is inside, if it went in by a face's front.
  pub density: Option<BulletDensity>,
}

impl Bullet {
  /// `SBullet::Init`: one of `shot`'s pellets leaving toward `direction`, a unit vector.
  pub fn fire(shot: &Shot, direction: Vec3) -> Self {
    Self {
      weapon: shot.weapon,
      owner: shot.shooter,
      ammo: shot.ammo.clone(),
      position: shot.aim.origin,
      direction,
      speed: shot.speed,
      max_speed: shot.speed,
      trajectory: BulletTrajectory {
        start_position: shot.aim.origin,
        start_velocity: direction * shot.speed,
      },
      life_time: 0.0,
      distance: 0.0,
      max_distance: shot.range,
      power: shot.power,
      impulse: shot.impulse,
      armor_piercing: shot.armor_piercing,
      is_ricochet_allowed: shot.is_ricochet_allowed,
      has_ricocheted: false,
      density: None,
    }
  }
}
