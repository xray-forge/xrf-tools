use xrf_game_contract::MovementInputState;
use xrf_game_serialization::StateSerialize;

/// Sprint toggle of a body (`g_sprint_toggle on`), turned over by each press and off by the walk when it stops.
///
/// It is kept outside the walking state, so a pose, a flight or a level entered keeps it, as X-Ray keeps
/// `mstate_wishful`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct MovementSprint {
  /// Count of the controller's sprint presses at the last read.
  presses: u8,
  is_on: bool,
}

impl MovementSprint {
  /// Returns whether sprinting is toggled on.
  pub fn is_on(&self) -> bool {
    self.is_on
  }

  /// Turns the toggle over once for each press `input` counted since the last read.
  pub(crate) fn take_presses(&mut self, input: &MovementInputState) {
    let presses: u8 = input.get_sprint_presses().wrapping_sub(self.presses);

    self.presses = input.get_sprint_presses();
    self.is_on ^= presses % 2 == 1;
  }

  /// Turns sprinting off until the next press.
  pub(crate) fn stop(&mut self) {
    self.is_on = false;
  }
}
