use std::sync::{Mutex, PoisonError};

use xrf_game_contract::MovementHeading;

/// Player's control rotation, owned by presentation.
///
/// The main thread turns it per mouse event, and the render thread reads it as late as possible. The simulation
/// receives the whole heading after each change, never raw counts. Recoil is not part of it: the drawn eye adds
/// `GameFrame::view`.
#[derive(Debug, Default)]
pub struct GameControlRotation {
  state: Mutex<GameControlRotationState>,
}

/// Heading, and whether it changed since it was last sent.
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

  /// Turns by mouse counts at `sensitivity` radians per count, clamped short of straight up or down.
  ///
  /// Positive counts turn right and look down.
  pub(crate) fn turn(&self, dx: f32, dy: f32, sensitivity: f32) {
    self.lock(|state| {
      state.heading = state.heading.turned(dx * sensitivity, dy * sensitivity);
      state.is_changed = true;
    });
  }

  /// Sets the heading the simulation already holds, as after a pose or a level's start.
  pub(crate) fn face(&self, heading: MovementHeading) {
    self.lock(|state| {
      state.heading = heading;
      state.is_changed = false;
    });
  }

  /// Takes the heading once after each change by the mouse.
  pub(crate) fn take_changed(&self) -> Option<MovementHeading> {
    self.lock(|state| std::mem::take(&mut state.is_changed).then_some(state.heading))
  }

  fn lock<T>(&self, read: impl FnOnce(&mut GameControlRotationState) -> T) -> T {
    read(&mut self.state.lock().unwrap_or_else(PoisonError::into_inner))
  }
}
