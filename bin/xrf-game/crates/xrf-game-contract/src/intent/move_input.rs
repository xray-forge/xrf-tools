use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::intent::movement_input_kind::MovementInputKind;
use crate::intent::movement_input_state::MovementInputState;

/// Movement input to a body: keys for a player, or a velocity for an AI.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub enum MoveInput {
  /// Movement keys held and toggles pressed, which the body's own rules turn into motion.
  #[state(tag = 0)]
  Keys(MovementInputState),
  /// Velocity along the ground in engine space, in metres a second.
  #[state(tag = 1)]
  Velocity(Vec3),
  /// Ground in engine space under a ledge the body stands on, which it steps down to.
  #[state(tag = 2)]
  StepDown(Vec3),
}

impl Default for MoveInput {
  /// Returns input with no key held.
  fn default() -> Self {
    Self::Keys(MovementInputState::default())
  }
}

impl MoveInput {
  /// Returns the keys held, or none for a body moved without them.
  pub fn get_keys(&self) -> MovementInputState {
    match self {
      Self::Keys(keys) => *keys,
      Self::Velocity(_) | Self::StepDown(_) => MovementInputState::default(),
    }
  }

  /// Returns the velocity, or zero for a body asked for none, such as one moved by keys.
  pub fn get_velocity(&self) -> Vec3 {
    match self {
      Self::Keys(_) | Self::StepDown(_) => Vec3::ZERO,
      Self::Velocity(velocity) => *velocity,
    }
  }

  /// Applies `kind` to the keys held, replacing any other input with keys.
  pub fn apply(&mut self, kind: MovementInputKind) {
    let mut keys: MovementInputState = self.get_keys();

    keys.apply(kind);

    *self = Self::Keys(keys);
  }
}
