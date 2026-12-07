use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::camera::movement_camera::MovementCamera;
use crate::camera::movement_heading::MovementHeading;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_config::MovementConfig;

/// A creature's moving body, a row of the world as Unreal's `UMoverComponent` is a component: its eye, its mode, its
/// walking state (the physics world's character controller and its strides) and whether it was stood elsewhere since
/// the last step. What it is asked to do comes from its controller's intent; how each mode moves is the game's
/// `MovementConfig`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mover {
  pub(crate) camera: MovementCamera,
  pub(crate) mode: MovementMode,
  pub(crate) walk: WalkState,
  pub(crate) strides: WalkStrides,
  /// Whether the camera was posed since the last step; walking moves its actor there and the step records a teleport.
  pub(crate) is_teleported: bool,
}

impl Mover {
  /// Creates a mover in `mode`, its eye at `camera`.
  pub fn new(camera: MovementCamera, mode: MovementMode) -> Self {
    Self {
      camera,
      mode,
      walk: WalkState::default(),
      strides: WalkStrides::default(),
      is_teleported: false,
    }
  }

  /// Returns the camera: the walking actor's upright eye, or the flying camera.
  pub fn get_camera(&self) -> &MovementCamera {
    &self.camera
  }

  pub fn get_mode(&self) -> MovementMode {
    self.mode
  }

  pub fn get_walk(&self) -> &WalkState {
    &self.walk
  }

  /// Returns the walking actor's footing at the last step; `None` in flight.
  pub fn get_footing(&self) -> Option<MovementFooting> {
    self.walk.footing
  }

  /// Returns the feet: below the eye while walking, at the camera in flight.
  pub fn get_feet(&self) -> Vec3 {
    match self.walk.character {
      Some(_) => self.camera.position - Vec3::Y * self.walk.eye,
      None => self.camera.position,
    }
  }

  /// Places the camera at `camera`; the next step teleports the creature there.
  pub fn stand(&mut self, camera: MovementCamera) {
    self.camera = camera;
    self.is_teleported = true;
  }

  /// Toggles between walking and flying, as noclip does.
  pub fn toggle_mode(&mut self) {
    self.mode = self.mode.toggled();
  }

  /// Moves into another level's physics world standing at `feet`, facing `heading`, the camera at `config`'s standing
  /// eye height over them in either mode. Walking state of the old level is dropped, and the next walking step creates
  /// the actor in the new world. The game teleports the creature's record to the entered level, so the next step moves
  /// it on instead of counting another teleport.
  pub fn enter_level(&mut self, config: &MovementConfig, (feet, heading): (Vec3, MovementHeading)) {
    let eye: f32 = config.modes.walk.get_eye_height(WalkStance::Standing);

    self.camera = MovementCamera::facing(feet + Vec3::Y * eye, heading);
    self.walk = WalkState::default();
    self.strides = WalkStrides::default();
  }
}

impl StateDigest for Mover {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      camera,
      mode,
      walk,
      strides,
      is_teleported,
    } = self;

    camera.digest(hasher);
    mode.digest(hasher);
    walk.digest(hasher);
    strides.digest(hasher);
    is_teleported.digest(hasher);
  }
}
