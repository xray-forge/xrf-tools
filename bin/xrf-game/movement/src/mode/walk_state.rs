use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;
use xrf_physics::CharacterControllerId;

use crate::mode::movement_footing::MovementFooting;
use crate::mode::walk_stance::WalkStance;

/// Walking state between steps: the character controller (`None` before walking or after it stops), stance and motion,
/// and the last footing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkState {
  pub character: Option<CharacterControllerId>,
  pub stance: WalkStance,
  /// Ground velocity in m/s, changing at the actor's acceleration.
  pub ground_velocity: Vec3,
  /// Vertical speed in m/s along `+y`: up after a jump, down while falling, zero standing.
  pub fall: f32,
  /// Current eye height over the feet in metres, easing to the stance height.
  pub eye: f32,
  pub footing: Option<MovementFooting>,
}

impl StateDigest for WalkState {
  /// Digests the actor by its engine number only, so the same walk in two worlds digests the same.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      character,
      stance,
      ground_velocity,
      fall,
      eye,
      footing,
    } = self;

    character.map(CharacterControllerId::get_raw).digest(hasher);
    stance.digest(hasher);
    ground_velocity.digest(hasher);
    fall.digest(hasher);
    eye.digest(hasher);
    footing.digest(hasher);
  }
}
