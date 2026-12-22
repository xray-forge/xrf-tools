use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

use crate::character_body::CharacterBody;
use crate::mode::movement_mode::MovementMode;
use crate::movement_config::MovementConfig;
use crate::movement_error::MovementError;

/// How a creature moves, a row of the world every online creature has, as Unreal's `UMoverComponent` is a component:
/// its mode and the velocity it moves at. Where it stands is its record's. What it is asked to do comes from its
/// controller's intent, which it never writes; one moved by keys keeps the rest in its [`CharacterBody`].
#[derive(Clone, Debug, Default, PartialEq, Archived)]
pub struct Mover {
  pub(crate) mode: MovementMode,
  /// Engine-space velocity in metres a second its last step moved it at: along the ground on foot, a jump or fall kept
  /// apart by its walk (`WalkState::fall`), and zero in flight.
  pub(crate) velocity: Vec3,
}

impl Mover {
  /// Creates a mover at rest in `mode`.
  pub fn new(mode: MovementMode) -> Self {
    Self {
      mode,
      velocity: Vec3::ZERO,
    }
  }

  pub fn get_mode(&self) -> MovementMode {
    self.mode
  }

  pub fn get_velocity(&self) -> Vec3 {
    self.velocity
  }

  /// Toggles between walking and flying, as noclip does, for the mover of `body`.
  ///
  /// # Errors
  ///
  /// Refuses, flying on, to walk where a walker standing under the body's camera would have its feet outside the
  /// physics world's frame.
  pub fn toggle_mode(&mut self, body: &CharacterBody, config: &MovementConfig) -> Result<(), MovementError> {
    let mode: MovementMode = self.mode.toggled();

    if mode == MovementMode::Walk {
      CharacterBody::check_standing(&body.camera, config)?;
    }

    self.mode = mode;

    Ok(())
  }
}
