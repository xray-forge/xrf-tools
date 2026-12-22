use xrf_game_archive::Archived;
use xrf_math::glam::Vec3;

use crate::intent::movement_input_kind::MovementInputKind;
use crate::intent::movement_input_state::MovementInputState;

/// How a controller asks its body to move: by keys the body's own rules turn into motion, as a player does, or at a
/// velocity worked out already, as an AI does (Unreal Mover `EMoveInputType`).
#[derive(Clone, Copy, Debug, PartialEq, Archived)]
pub enum MoveInput {
  /// The movement keys held and toggles pressed.
  #[archived(tag = 0)]
  Keys(MovementInputState),
  /// Engine-space velocity along the ground in metres a second.
  #[archived(tag = 1)]
  Velocity(Vec3),
}

impl Default for MoveInput {
  /// No key held.
  fn default() -> Self {
    Self::Keys(MovementInputState::default())
  }
}

impl MoveInput {
  /// Returns the keys held; none for a controller asking a velocity.
  pub fn get_keys(&self) -> MovementInputState {
    match self {
      Self::Keys(keys) => *keys,
      Self::Velocity(_) => MovementInputState::default(),
    }
  }

  /// Returns the velocity asked; zero for a controller holding keys, which only its body's rules make one.
  pub fn get_velocity(&self) -> Vec3 {
    match self {
      Self::Keys(_) => Vec3::ZERO,
      Self::Velocity(velocity) => *velocity,
    }
  }

  /// Applies `kind` to the keys held, a velocity asked giving way to them.
  pub fn apply(&mut self, kind: MovementInputKind) {
    let mut keys: MovementInputState = self.get_keys();

    keys.apply(kind);

    *self = Self::Keys(keys);
  }
}
