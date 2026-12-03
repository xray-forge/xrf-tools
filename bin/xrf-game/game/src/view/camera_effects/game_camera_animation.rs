use std::sync::Arc;
use std::time::Duration;

use xrf_animation_envelope::AnimationPlayback;
use xrf_anm::AnmFile;
use xrf_game_movement::MovementCamera;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::view::camera_effects::game_camera_shake::GameCameraShake;

/// Camera animation playing once over the view at a fixed strength (`CAnimatorCamLerpEffectorConst`), as a move
/// effect does.
#[derive(Clone, Debug)]
pub(crate) struct GameCameraAnimation {
  animation: Arc<AnmFile>,
  /// Seconds it has played.
  played: f32,
  /// Share of the animation shown, from none to all of it.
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

  /// Plays it `seconds` on.
  pub(crate) fn advance(&mut self, seconds: f32) {
    self.played += seconds;
  }

  /// Returns whether it has played out, holding its last frame no longer (`CObjectAnimator::GetLength`).
  pub(crate) fn is_over(&self) -> bool {
    self.played >= self.animation.get_duration_seconds()
  }

  /// Returns `camera` moved by the animation where it has played to: its position along the camera's axes and its
  /// rotation as the object animator hands it to `setXYZi`, both at its strength.
  pub(crate) fn apply(&self, camera: &MovementCamera) -> MovementCamera {
    let time: f32 = self
      .animation
      .get_played_time(Duration::from_secs_f32(self.played.max(0.0)), AnimationPlayback::Once);
    let (position, rotation): (Vector3d, Vector3d) = self.animation.evaluate(time);

    GameCameraShake {
      position: Vec3::new(position.x, position.y, position.z),
      heading: -rotation.y,
      pitch: -rotation.x,
      bank: -rotation.z,
    }
    .apply(camera, self.strength)
  }
}
