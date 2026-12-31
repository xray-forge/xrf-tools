use std::time::Duration;

use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::projectile::projectile_definition::ProjectileDefinition;

/// Flight of an object thrown or launched. Its place is the object's own.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct Projectile {
  /// Creature that threw it, whom its explosion is credited to.
  #[state(required)]
  pub owner: ObjectId,
  /// Weapon that launched it; `None` for one thrown by hand.
  pub weapon: Option<ObjectId>,
  /// Metres a second in engine space.
  pub velocity: Vec3,
  /// Tick of the throw, from which its fuse and its engine count.
  pub thrown: u64,
  /// Whether it has hit something. Until then it passes through its owner.
  pub has_bounced: bool,
  /// Whether it lies still, until its fuse ends it or its support goes.
  pub is_resting: bool,
  /// Whether a blast set it off, so it ends at the next step.
  pub is_set_off: bool,
  /// Place it has stayed near since the tick `anchored`, by which it is found to have settled.
  pub anchor: Vec3,
  pub anchored: u64,
}

impl Projectile {
  /// Creates the flight of an object that `owner` throws with `velocity` at the tick `thrown`.
  pub fn new(owner: ObjectId, velocity: Vec3, thrown: u64) -> Self {
    Self {
      owner,
      weapon: None,
      velocity,
      thrown,
      has_bounced: false,
      is_resting: false,
      is_set_off: false,
      anchor: Vec3::ZERO,
      anchored: thrown,
    }
  }

  /// Makes it one that `weapon` launched.
  pub fn with_weapon(self, weapon: ObjectId) -> Self {
    Self {
      weapon: Some(weapon),
      ..self
    }
  }

  /// Returns the time until its fuse ends it, or `None` when only a contact does.
  pub fn find_fuse_left(&self, definition: &ProjectileDefinition, time: &LoopTime) -> Option<Duration> {
    Some(self.find_left(definition.fuse.time?, time))
  }

  /// Returns the time its engine still burns, zero once burnt out, or `None` without an engine.
  pub fn find_burn_left(&self, definition: &ProjectileDefinition, time: &LoopTime) -> Option<Duration> {
    Some(self.find_left(definition.engine.as_ref()?.time, time))
  }

  /// Returns whether its engine burns at `time`.
  pub fn is_burning(&self, definition: &ProjectileDefinition, time: &LoopTime) -> bool {
    self
      .find_burn_left(definition, time)
      .is_some_and(|left| !left.is_zero())
  }

  /// Returns what is left at `time` of `seconds` counted in whole ticks from the throw.
  fn find_left(&self, seconds: f32, time: &LoopTime) -> Duration {
    let ticks: u64 = time.count_ticks(Duration::try_from_secs_f32(seconds).unwrap_or(Duration::MAX));
    let left: u64 = ticks.saturating_sub(time.tick.saturating_sub(self.thrown));

    time.step.saturating_mul(u32::try_from(left).unwrap_or(u32::MAX))
  }
}
