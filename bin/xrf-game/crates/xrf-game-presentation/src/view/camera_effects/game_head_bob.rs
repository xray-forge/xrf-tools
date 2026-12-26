use xrf_game_movement::{MovementCamera, MovementMode, WalkPace, WalkStance};
use xrf_game_state::GameFrame;
use xrf_math::glam::Vec3;

use crate::view::camera_effects::game_camera_shake::GameCameraShake;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;

/// Head bob of the walking actor's view (`CEffectorBobbing`): the eye rises on every step and the view sways.
///
/// It fades in while the actor's keys move it and out otherwise, over a fifth of a second.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct GameHeadBob {
  config: GameHeadBobConfig,
  /// Seconds the bob has run, also while standing (`fTime`).
  time: f32,
  /// Share of the bob applied, from 0 to 1 (`fReminderFactor`).
  shown: f32,
}

impl GameHeadBob {
  /// Change of the applied share per second (`SPEED_REMINDER`).
  const FADE_RATE: f32 = 5.0;

  /// Factor on the swing and pace while crouched (`CROUCH_FACTOR`).
  const CROUCH_FACTOR: f32 = 0.75;

  pub(crate) fn new(config: GameHeadBobConfig) -> Self {
    Self {
      config,
      ..Self::default()
    }
  }

  /// Advances the bob by `seconds` with the walk of `frame` and returns `camera` with it applied.
  ///
  /// Running and sprinting use the run settings, except in a low crouch (`isActorAccelerated`). Other movement uses the
  /// limp settings while limping and the walk settings otherwise. Crouching scales them all.
  pub(crate) fn apply(&mut self, camera: &MovementCamera, frame: &GameFrame, seconds: f32) -> MovementCamera {
    let is_moving: bool = frame.mode == MovementMode::Walk && frame.control > 0.0;
    let fade: f32 = if is_moving { Self::FADE_RATE } else { -Self::FADE_RATE };

    self.time += seconds;
    self.shown = (self.shown + fade * seconds).clamp(0.0, 1.0);

    if self.shown <= 0.0 {
      return *camera;
    }

    let is_accelerated: bool = frame.gait != Some(WalkPace::Walk) && frame.stance != WalkStance::CrouchingLow;
    let crouch: f32 = if frame.stance == WalkStance::Standing {
      1.0
    } else {
      Self::CROUCH_FACTOR
    };
    let (amplitude, speed): (f32, f32) = if is_accelerated {
      (self.config.run_amplitude, self.config.run_speed)
    } else if frame.is_limping {
      (self.config.limp_amplitude, self.config.limp_speed)
    } else {
      (self.config.walk_amplitude, self.config.walk_speed)
    };
    let phase: f32 = speed * self.time * crouch;
    let swing: f32 = amplitude * crouch * self.shown;
    let rise: f32 = (phase.sin() * swing).abs();
    let sway: f32 = phase.cos() * swing;
    let lifted: MovementCamera = MovementCamera {
      position: camera.position + Vec3::Y * rise,
      ..*camera
    };

    GameCameraShake {
      position: Vec3::ZERO,
      heading: sway,
      pitch: rise,
      bank: sway,
    }
    .apply(&lifted, 1.0)
  }
}
