use std::sync::{Mutex, PoisonError};

use xrf_game_contract::MovementHeading;

/// Player control rotation owned by presentation. The main thread turns it per mouse event, the render thread reads it
/// as late as possible, and the simulation receives the whole heading each changed frame, never raw counts. The view a
/// recoil kicks is the game's own (`GameFrame::view`), which the drawn eye adds to this heading.
#[derive(Debug, Default)]
pub struct GameControlRotation {
  state: Mutex<GameControlRotationState>,
}

/// Heading and whether it changed since last sent.
#[derive(Clone, Copy, Debug, Default)]
struct GameControlRotationState {
  heading: MovementHeading,
  is_changed: bool,
}

impl GameControlRotation {
  /// Returns the current heading.
  pub fn get(&self) -> MovementHeading {
    self.lock(|state| state.heading)
  }

  /// Turns by mouse counts at `sensitivity` radians per count: right turns right, down looks down, clamped short of
  /// straight up or down.
  pub(crate) fn turn(&self, dx: f32, dy: f32, sensitivity: f32) {
    self.lock(|state| {
      state.heading = state.heading.turned(dx * sensitivity, dy * sensitivity);
      state.is_changed = true;
    });
  }

  /// Faces `heading`, already held by the simulation, as a pose or level start sets it.
  pub(crate) fn face(&self, heading: MovementHeading) {
    self.lock(|state| {
      state.heading = heading;
      state.is_changed = false;
    });
  }

  /// Takes the heading once after each change.
  pub(crate) fn take_changed(&self) -> Option<MovementHeading> {
    self.lock(|state| std::mem::take(&mut state.is_changed).then_some(state.heading))
  }

  fn lock<T>(&self, read: impl FnOnce(&mut GameControlRotationState) -> T) -> T {
    read(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
  }
}
