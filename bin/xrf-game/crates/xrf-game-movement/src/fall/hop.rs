use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, PhysicsWorld};

use crate::fall::jump_arc::JumpArc;
use crate::floor::nav_floor::NavFloor;
use crate::floor::nav_floor_location::NavFloorLocation;

/// Small jump back to the AI map from something it does not cover: a crate, a railing or another creature.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hop;

impl Hop {
  /// Most hops tried before a creature is put on the nearest floor.
  pub(crate) const MOST: u32 = 3;

  /// Metres beside the creature within which floor is searched.
  const REACH: f32 = 2.5;

  /// Metres the hop rises over the higher of its two ends.
  const RISE: f32 = 0.3;

  /// Most metres between the ground and the map's floor for them to count as the same.
  const FLOOR_TOLERANCE: f32 = 0.3;

  /// Returns the launch velocity in m/s of `character`'s hop from `feet` to the nearest floor it can reach freely, or
  /// `None` without one.
  ///
  /// `attempt` counts from 0 and skips that many of the nearest reachable floors.
  ///
  /// # Errors
  ///
  /// Returns an error when a place is out of the physics world's range.
  pub(crate) fn find(
    physics: &PhysicsWorld,
    character: &CharacterControllerSettings,
    floor: &dyn NavFloor,
    feet: Vec3,
    attempt: u32,
  ) -> XrfResult<Option<Vec3>> {
    let mut passed: u32 = 0;

    for NavFloorLocation { position, .. } in floor.find_below(feet, Self::REACH) {
      let arc: JumpArc = JumpArc::over(feet, position, Self::RISE);

      // The hop is about to land once it comes down close over the floor.
      let is_landing = |feet: Vec3, seconds: f32| {
        arc.velocity.y + PhysicsWorld::GRAVITY.y * seconds < 0.0 && feet.y < position.y + Self::FLOOR_TOLERANCE
      };

      if !Self::is_floor_bare(physics, feet, position)? || !arc.is_clear(physics, character, is_landing)? {
        continue;
      }

      if passed == attempt {
        return Ok(Some(arc.velocity));
      }

      passed += 1;
    }

    Ok(None)
  }

  /// Returns whether the first ground under the height of `feet` over `to` is the map's floor, not something standing
  /// on it.
  fn is_floor_bare(physics: &PhysicsWorld, feet: Vec3, to: Vec3) -> XrfResult<bool> {
    let over: f32 = (feet.y - to.y).max(0.0) + Self::RISE;
    let ground: Option<f32> = physics.find_ground(to + Vec3::Y * over, over + Self::FLOOR_TOLERANCE)?;

    Ok(ground.is_some_and(|ground| (ground - to.y).abs() <= Self::FLOOR_TOLERANCE))
  }
}
