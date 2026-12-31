use std::time::Duration;

use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::state::game_projectile_stage::GameProjectileStage;

/// Projectile in flight as the tools show it: its row, its place and what its definition says of its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameProjectile {
  pub id: ObjectId,
  /// Creature that its explosion is credited to.
  pub owner: ObjectId,
  /// Weapon that launched it; `None` for one thrown by hand.
  pub weapon: Option<ObjectId>,
  /// Position in engine space.
  pub position: Vec3,
  /// Metres a second in engine space.
  pub velocity: Vec3,
  pub stage: GameProjectileStage,
  /// Time until its fuse ends it; `None` when only a contact does.
  pub fuse_left: Option<Duration>,
  /// Whether the first thing it hits ends it.
  pub is_ended_by_contact: bool,
  /// Time its engine still burns, zero once burnt out; `None` without an engine.
  pub burn_left: Option<Duration>,
  /// Power of a blast's hit that sets it off; `None` when none does.
  pub detonation_power: Option<f32>,
}
