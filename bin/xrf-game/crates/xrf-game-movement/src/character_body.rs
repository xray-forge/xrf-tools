use xrf_error::XrfResult;
use xrf_game_archive::Archived;
use xrf_game_contract::MovementHeading;
use xrf_game_objects::TeleportCause;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::camera::movement_camera::MovementCamera;
use crate::input::movement_sprint::MovementSprint;
use crate::mode::movement_footing::MovementFooting;
use crate::mode::movement_mode::MovementMode;
use crate::mode::walk_stance::WalkStance;
use crate::mode::walk_state::WalkState;
use crate::mode::walk_strides::WalkStrides;
use crate::movement_config::MovementConfig;
use crate::movement_error::MovementError;

/// The body of a creature moved by keys, a row beside its `Mover` only the player has today: its eye, its walking state
/// (the physics world's character controller), its strides, its sprint toggle and why it was stood elsewhere since the
/// last step, if it was (Godot `CharacterBody3D`). How each mode moves it is the game's `MovementConfig`.
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct CharacterBody {
  pub(crate) camera: MovementCamera,
  pub(crate) walk: WalkState,
  pub(crate) strides: WalkStrides,
  pub(crate) sprint: MovementSprint,
  /// Why the camera was stood elsewhere since the last step; walking moves its actor there and the step teleports the
  /// creature's record for it.
  #[archived(
    transient = "set by a command or the movement step and taken by the same tick's movement step, which every \
                          body takes, so never pending between ticks where saves are written"
  )]
  pub(crate) teleport: Option<TeleportCause>,
}

impl CharacterBody {
  /// Creates a body whose eye is at `camera`.
  pub fn new(camera: MovementCamera) -> Self {
    Self {
      camera,
      ..Self::default()
    }
  }

  /// Returns the camera: the walking actor's upright eye, or the flying camera.
  pub fn get_camera(&self) -> &MovementCamera {
    &self.camera
  }

  pub fn get_walk(&self) -> &WalkState {
    &self.walk
  }

  /// Returns the sprint toggle: on from a press until a press or the walk ends it.
  pub fn get_sprint(&self) -> MovementSprint {
    self.sprint
  }

  /// Returns the walking actor's footing at the last step; `None` in flight.
  pub fn get_footing(&self) -> Option<MovementFooting> {
    self.walk.footing
  }

  /// Returns the feet: below the eye while walking, at the camera in flight.
  pub fn get_feet(&self) -> Vec3 {
    match self.walk.character.is_held() {
      true => self.camera.position - Vec3::Y * self.walk.eye,
      false => self.camera.position,
    }
  }

  /// Places the camera of a body moving in `mode` at `camera`; the next step teleports the creature there. A flyer goes
  /// anywhere, as flying never touches the physics world.
  ///
  /// # Errors
  ///
  /// Refuses, placing nothing, to stand a walker under a camera where its feet, as `config` stands it, would lie
  /// outside the physics world's frame.
  pub fn stand(
    &mut self,
    camera: MovementCamera,
    mode: MovementMode,
    config: &MovementConfig,
  ) -> Result<(), MovementError> {
    if mode == MovementMode::Walk {
      Self::check_standing(&camera, config)?;
    }

    self.place(camera, TeleportCause::Pose);

    Ok(())
  }

  /// Places the camera at `camera`, a place a walker is known to fit, for `cause`; the next step teleports the creature
  /// there.
  pub(crate) fn place(&mut self, camera: MovementCamera, cause: TeleportCause) {
    self.camera = camera;
    self.teleport = Some(cause);
  }

  /// Stands the body at `feet` looking where it does, its eye at `config`'s standing height and its walk begun anew by
  /// its next step, which makes its actor there.
  pub(crate) fn stand_at(&mut self, config: &MovementConfig, feet: Vec3) {
    self.camera.position = feet + Vec3::Y * config.modes.walk.get_eye_height(WalkStance::Standing);
    self.walk = WalkState::default();
    self.strides = WalkStrides::default();
  }

  /// Stands the body up at `feet` in `stance`, as its knockdown ends: its walk begins anew there, its actor made in
  /// `physics` at once.
  ///
  /// # Errors
  ///
  /// Returns an error when the physics world refuses the actor or its shape.
  pub(crate) fn rise(
    &mut self,
    config: &MovementConfig,
    physics: &mut PhysicsWorld,
    feet: Vec3,
    stance: WalkStance,
  ) -> XrfResult {
    let eye: f32 = config.modes.walk.get_eye_height(stance);

    self.camera.position = feet + Vec3::Y * eye;
    self.strides = WalkStrides::default();
    self.walk = WalkState {
      stance,
      eye,
      ..WalkState::default()
    };

    config.modes.walk.rebind(&mut self.walk, physics, feet)
  }

  /// Refuses a camera under which a walker, as `config` stands one, would have its feet outside the physics world's
  /// frame, where the walking step could not make it: the one rule a pose and a walk toggled on both keep.
  pub(crate) fn check_standing(camera: &MovementCamera, config: &MovementConfig) -> Result<(), MovementError> {
    let feet: Vec3 = camera.position - Vec3::Y * config.modes.walk.get_eye_height(WalkStance::Standing);

    match PhysicsWorld::is_in_frame(feet) {
      true => Ok(()),
      false => Err(MovementError::OutsidePhysics { feet }),
    }
  }

  /// Moves into another level's physics world standing at `feet`, facing `heading`, the camera at `config`'s standing
  /// eye height over them in either mode. Walking state of the old level is dropped, the sprint toggle kept, and the
  /// next walking step creates the actor in the new world. The game teleports the creature's record to the entered
  /// level, so the next step moves it on instead of counting another teleport.
  pub fn enter_level(&mut self, config: &MovementConfig, feet: Vec3, heading: MovementHeading) {
    self.stand_at(config, feet);
    self.camera = MovementCamera::facing(self.camera.position, heading);
  }
}
