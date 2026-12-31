use xrf_game_objects::{EntityName, ObjectId};

use crate::combat::shot_aim::ShotAim;

/// Projectile leaving a launcher, which the game makes an object of the level.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectileLaunch {
  /// Creature holding the launcher, to whom the projectile's explosion is credited.
  pub shooter: ObjectId,
  /// Launcher it leaves.
  pub weapon: ObjectId,
  /// Entity of the projectile.
  pub projectile: EntityName,
  pub aim: ShotAim,
  /// Speed in metres a second.
  pub speed: f32,
  /// Whether it leaves above the aim, so that it comes down where the aim meets something.
  pub is_drop_compensated: bool,
}
