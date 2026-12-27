use xrf_error::XrfResult;
use xrf_game_contract::MovementHeading;
use xrf_game_objects::TeleportCause;
use xrf_game_serialization::StateSerialize;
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

/// Body of a creature moved by keys, which only the player is today, in a row beside its `Mover`.
///
/// Holds the eye, the walking state with its physics character, the strides, the sprint toggle and a pending teleport.
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct CharacterBody {
  pub(crate) camera: MovementCamera,
  pub(crate) walk: WalkState,
  pub(crate) strides: WalkStrides,
  pub(crate) sprint: MovementSprint,
  /// Cause of a camera placement since the last step, which makes the next step move the walking actor there and
  /// teleport the creature's record.
  #[state(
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

  /// Returns the sprint toggle.
  pub fn get_sprint(&self) -> MovementSprint {
    self.sprint
  }

  /// Returns the walking actor's footing at the last step, or `None` in flight.
  pub fn get_footing(&self) -> Option<MovementFooting> {
    self.walk.footing
  }

  /// Returns the feet, which are below the eye while walking and at the camera in flight.
  pub fn get_feet(&self) -> Vec3 {
    match self.walk.character.is_held() {
      true => self.camera.position - Vec3::Y * self.walk.eye,
      false => self.camera.position,
    }
  }

  /// Places the camera of a body moving in `mode` at `camera`; the next step teleports the creature there.
  ///
  /// A flyer can be placed anywhere, because flying never touches the physics world.
  ///
  /// # Errors
  ///
  /// Returns an error, placing nothing, when a walker's feet under the camera would lie outside the physics world's
  /// frame.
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

  /// Places the camera at `camera`, where a walker is known to fit; the next step teleports the creature there for
  /// `cause`.
  pub(crate) fn place(&mut self, camera: MovementCamera, cause: TeleportCause) {
    self.camera = camera;
    self.teleport = Some(cause);
  }

  /// Stands the body at `feet` with its view kept and its eye at standing height. The next step starts its walk anew
  /// and creates its actor there.
  pub(crate) fn stand_at(&mut self, config: &MovementConfig, feet: Vec3) {
    self.camera.position = feet + Vec3::Y * config.modes.walk.get_eye_height(WalkStance::Standing);
    self.walk = WalkState::default();
    self.strides = WalkStrides::default();
  }

  /// Stands the body up at `feet` in `stance` after a knockdown, with a new walk and its actor created in `physics` at
  /// once.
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

  /// Refuses a camera under which a standing walker's feet would lie outside the physics world's frame, where no actor
  /// can be created.
  pub(crate) fn check_standing(camera: &MovementCamera, config: &MovementConfig) -> Result<(), MovementError> {
    let feet: Vec3 = camera.position - Vec3::Y * config.modes.walk.get_eye_height(WalkStance::Standing);

    match PhysicsWorld::is_in_frame(feet) {
      true => Ok(()),
      false => Err(MovementError::OutsidePhysics { feet }),
    }
  }

  /// Stands the body at `feet` facing `heading` in another level, its camera at standing eye height in either mode.
  ///
  /// The old level's walking state is dropped and the sprint toggle kept. The next walking step creates the actor in
  /// the new world and moves the record, which the game itself teleports to the level.
  pub fn enter_level(&mut self, config: &MovementConfig, feet: Vec3, heading: MovementHeading) {
    self.stand_at(config, feet);
    self.camera = MovementCamera::facing(self.camera.position, heading);
  }
}
