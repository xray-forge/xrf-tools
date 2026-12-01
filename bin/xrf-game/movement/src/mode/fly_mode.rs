use std::time::Duration;

use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::camera::movement_camera::MovementCamera;
use crate::input::movement_action::MovementAction;
use crate::input::movement_input_state::MovementInputState;

/// A free camera, as a spectator flies: it faces as presentation turned it, forward and back fly where it looks,
/// sideways along its right, up and down straight up and down, through everything.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlyMode {
  /// Metres a second.
  pub speed: f32,
  /// What the speed is multiplied by while the accel action is held.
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
  /// Flies `camera` where it faces by what is held for `step`. Motion with nothing changed is a straight line, so one
  /// long step flies as far as many short ones: presentation's free camera flies by this rule from its last change.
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
