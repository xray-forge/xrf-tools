use std::time::Duration;

use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::camera::movement_camera::MovementCamera;
use crate::input::movement_action::MovementAction;
use crate::input::movement_input_state::MovementInputState;

/// Free spectator camera that flies through everything: forward and back along the view, sideways along its right, up
/// and down vertically.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlyMode {
  /// Speed in metres per second.
  pub speed: f32,
  /// Speed multiplier while accel is held.
  pub boost: f32,
}

impl Default for FlyMode {
  fn default() -> Self {
    Self {
      speed: 10.0,
      boost: 4.0,
    }
  }
}

impl StateDigest for FlyMode {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { speed, boost } = self;

    speed.digest(hasher);
    boost.digest(hasher);
  }
}

impl FlyMode {
  /// Flies `camera` for `step` by the held input. Unchanged input moves in a straight line, so one long step equals
  /// many short ones; presentation's free camera relies on this.
  pub fn step(&self, camera: &mut MovementCamera, input: &MovementInputState, step: Duration) {
    let forward: f32 = input.get_axis(MovementAction::Forward, MovementAction::Back);
    let strafe: f32 = input.get_axis(MovementAction::Right, MovementAction::Left);
    let rise: f32 = input.get_axis(MovementAction::Up, MovementAction::Down);
    let direction: Vec3 = camera.get_forward() * forward + camera.get_right() * strafe + Vec3::Y * rise;

    if direction == Vec3::ZERO {
      return;
    }

    let speed: f32 = self.speed
      * if input.is_held(MovementAction::Accel) {
        self.boost
      } else {
        1.0
      };

    // Diagonals fly no faster than straight lines.
    camera.position += direction.normalize() * speed * step.as_secs_f32();
  }
}
