use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::character_body::CharacterBody;
use crate::fall::fall_state::FallState;
use crate::mode::movement_mode::MovementMode;
use crate::movement_config::MovementConfig;
use crate::movement_error::MovementError;

/// Mode and velocity of a creature's movement, a row every online creature has.
///
/// The creature's record holds its place, and its controller's intent what it should do. A creature moved by keys keeps
/// the rest in its [`CharacterBody`].
#[derive(Clone, Debug, Default, PartialEq, StateSerialize)]
pub struct Mover {
  pub(crate) mode: MovementMode,
  /// Engine-space velocity in m/s of the last step.
  ///
  /// It is horizontal on foot, where `WalkState::fall` holds the vertical speed of a jump or fall, and zero in flight.
  pub(crate) velocity: Vec3,
  /// Velocity change in m/s that the next step takes (Unreal `PendingLaunchVelocity`).
  pub(crate) launch: Option<Vec3>,
  /// State of the fall; default when not falling or down.
  pub(crate) fall: FallState,
  /// Tick until which nothing knocks the creature down, after it got up.
  pub(crate) steady_until: u64,
}

impl Mover {
  /// Creates a mover at rest in `mode`.
  pub fn new(mode: MovementMode) -> Self {
    Self {
      mode,
      velocity: Vec3::ZERO,
      launch: None,
      fall: FallState::default(),
      steady_until: 0,
    }
  }

  /// Creates the mover of a body that lies at `place`, its way back if it comes to life and finds no ground or goes
  /// offline.
  pub fn lying_at(place: Vec3) -> Self {
    Self {
      fall: FallState::begin(place),
      ..Self::new(MovementMode::Down)
    }
  }

  pub fn get_mode(&self) -> MovementMode {
    self.mode
  }

  pub fn get_velocity(&self) -> Vec3 {
    self.velocity
  }

  /// Adds `change` in m/s to the velocity at the next step, on top of any launch still pending (Unreal
  /// `LaunchCharacter`).
  ///
  /// A walker of the navigation mesh leaves it and falls until it lands. One moved by keys is thrown as by its own
  /// jump. A creature flying or down ignores it.
  pub fn launch(&mut self, change: Vec3) {
    self.launch = Some(self.launch.unwrap_or(Vec3::ZERO) + change);
  }

  /// Returns whether the next step falls through the physics world, for which the caller must provide a character.
  pub fn needs_character(&self) -> bool {
    match self.mode {
      MovementMode::Falling => true,
      MovementMode::NavWalk => self.launch.is_some(),
      MovementMode::Fly | MovementMode::Walk | MovementMode::Down => false,
    }
  }

  /// Toggles between walking and flying (noclip) for the mover of `body`.
  ///
  /// # Errors
  ///
  /// Returns an error, still flying, when a walker's feet under the camera would lie outside the physics world's frame.
  pub fn toggle_mode(&mut self, body: &CharacterBody, config: &MovementConfig) -> Result<(), MovementError> {
    let mode: MovementMode = self.mode.toggled();

    if mode == MovementMode::Walk {
      CharacterBody::check_standing(&body.camera, config)?;
    }

    self.mode = mode;

    Ok(())
  }
}
