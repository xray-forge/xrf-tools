use std::sync::Arc;
use std::time::Duration;

use xray_animation_envelope::AnimationPlayback;
use xray_anm::{AnmFile, AnmPose};
use xrf_game_movement::MovementCamera;
use xrf_math::glam::Vec3;

use crate::view::camera_effects::game_camera_shake::GameCameraShake;

/// Camera animation played once over the view at a fixed strength, as a move effect does
/// (`CAnimatorCamLerpEffectorConst`).
#[derive(Clone, Debug)]
pub(crate) struct GameCameraAnimation {
  animation: Arc<AnmFile>,
  /// Seconds played so far.
  played: f32,
  /// Share of the animation applied, from 0 to 1.
  strength: f32,
}

impl GameCameraAnimation {
  pub(crate) fn new(animation: Arc<AnmFile>, strength: f32) -> Self {
    Self {
      animation,
      played: 0.0,
      strength,
    }
  }

  /// Advances it by `seconds`.
  pub(crate) fn advance(&mut self, seconds: f32) {
    self.played += seconds;
  }

  /// Returns whether the animation has ended; its last frame is not held (`CObjectAnimator::GetLength`).
  pub(crate) fn is_over(&self) -> bool {
    self.played >= self.animation.get_duration_seconds()
  }

  /// Returns `camera` moved and turned by the animation's current frame at its strength.
  ///
  /// The position is along the camera's axes, and the rotation follows the order the object animator passes to
  /// `setXYZi`.
  pub(crate) fn apply(&self, camera: &MovementCamera) -> MovementCamera {
    let time: f32 = self
      .animation
      .get_played_time(Duration::from_secs_f32(self.played.max(0.0)), AnimationPlayback::Once);
    let AnmPose { position, rotation } = self.animation.evaluate(time);

    GameCameraShake {
      position: Vec3::new(position.x, position.y, position.z),
      heading: -rotation.y,
      pitch: -rotation.x,
      bank: -rotation.z,
    }
    .apply(camera, self.strength)
  }
}
