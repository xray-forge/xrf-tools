use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_physics::{
  CharacterControllerId, CharacterControllerSettings, CharacterControllerState, GroundState, PhysicsWorld,
};

use crate::fall::fall_step::FallStep;
use crate::mode::walk_mode::WalkMode;

/// Falling through the physics world, as a launched creature does until ground holds it (Unreal `MOVE_Falling`), by the
/// rules the walking actor falls by; nothing steers it. Its character is made on its feet for each step and leaves
/// after it: one made anew moves on bit for bit as one kept would, so nothing of a fall lives in the physics world for
/// a load, a level change or a creature gone offline to carry over.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FallMode;

impl FallMode {
  /// Speed down in m/s under which a creature on ground too steep to stand on no longer slides: it is wedged there. A
  /// tick of gravity asks for four times as much, so one hanging at the top of its rise is not taken for one held.
  const HELD_SPEED: f32 = 0.05;

  /// Height in metres over the feet that ground is looked for from as a creature leaves it: the AI map it walked may
  /// lie that far under the level's faces, which would let it fall between them.
  const GROUND_PROBE: f32 = 0.5;

  /// Returns `feet` raised onto a level face just over them, where the fall starts.
  ///
  /// # Errors
  ///
  /// Returns an error when the feet are out of the physics world's range.
  pub(crate) fn find_start(physics: &PhysicsWorld, feet: Vec3) -> XrfResult<Vec3> {
    let over: Vec3 = feet + Vec3::Y * Self::GROUND_PROBE;
    let distance: Option<f32> = physics.cast_solid_ray(over, Vec3::NEG_Y * Self::GROUND_PROBE)?;

    Ok(distance.map_or(feet, |distance| over + Vec3::NEG_Y * distance))
  }

  /// Falls from `feet` at `velocity` for `seconds` as `character`.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the character or its move.
  pub(crate) fn step(
    physics: &mut PhysicsWorld,
    character: &CharacterControllerSettings,
    feet: Vec3,
    velocity: Vec3,
    seconds: f32,
  ) -> XrfResult<FallStep> {
    let mut velocity: Vec3 = (velocity + PhysicsWorld::GRAVITY * seconds).clamp_length_max(WalkMode::SPEED_LIMIT);
    // The speed it meets the ground at, before the ground stops it.
    let impact: f32 = (-velocity.y).max(0.0);
    let id: CharacterControllerId = physics.create_character(character, feet)?;
    let moved: XrfResult<CharacterControllerState> = physics.move_character(id, velocity, seconds);

    physics.remove_character(id)?;

    let after: CharacterControllerState = moved?;
    let climb: f32 = (after.feet.y - feet.y) / seconds;
    let is_held: bool = match after.ground {
      GroundState::OnGround => true,
      GroundState::OnSteepGround => climb > -Self::HELD_SPEED && impact > 2.0 * Self::HELD_SPEED,
      GroundState::InAir => false,
    };

    // It rises and falls no faster than its feet did: a ceiling ends a rise, and ground gives a fall no speed.
    velocity.y = velocity.y.clamp(climb.min(0.0), climb.max(0.0));

    Ok(FallStep {
      velocity,
      impact,
      // Leaving the ground, it may still touch it for a tick.
      is_landed: is_held && impact > 0.0,
      after,
    })
  }
}
