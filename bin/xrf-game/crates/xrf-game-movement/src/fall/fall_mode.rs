use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_physics::{
  CharacterControllerId, CharacterControllerSettings, CharacterControllerState, GroundState, PhysicsWorld,
};

use crate::fall::fall_step::FallStep;
use crate::mode::walk_mode::WalkMode;

/// Fall of a launched creature through the physics world until ground holds it (Unreal `MOVE_Falling`). Nothing steers
/// it.
///
/// Each step creates the character on its feet and removes it afterwards. A new character moves on bit for bit as a
/// kept one would, so the physics world holds no state of a fall for a load, a level change or going offline to carry
/// over.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FallMode;

impl FallMode {
  /// Downward speed in m/s below which a creature on ground too steep to stand on counts as wedged there.
  ///
  /// One tick of gravity gives four times as much, so a creature at the top of its rise does not count as held.
  const HELD_SPEED: f32 = 0.05;

  /// Height in metres over the feet from which ground is searched as a creature leaves the AI map.
  ///
  /// The map may lie that far under the level's faces, and a creature starting there would fall between them.
  const GROUND_PROBE: f32 = 0.5;

  /// Returns the start of a fall: `feet`, raised onto a level face just over them if there is one.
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
    // Speed before the ground stops the fall.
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

    // The vertical speed stays within what the feet did: a ceiling ends a rise, and ground gives a fall no speed.
    velocity.y = velocity.y.clamp(climb.min(0.0), climb.max(0.0));

    Ok(FallStep {
      velocity,
      impact,
      // A creature leaving the ground may still touch it for a tick.
      is_landed: is_held && impact > 0.0,
      after,
    })
  }
}
