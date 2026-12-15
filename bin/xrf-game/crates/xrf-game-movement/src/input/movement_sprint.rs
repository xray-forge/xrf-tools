use xrf_game_archive::Archived;
use xrf_game_contract::MovementInputState;

/// The body's sprint toggle (`g_sprint_toggle on`): turned on and off by the controller's presses, which it counts as
/// the intent counts them, and ended by the walk as stopping does. It outlives the walking state, so a pose, a flight
/// or a level entered keeps it as X-Ray keeps `mstate_wishful`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Archived)]
pub struct MovementSprint {
  /// The controller's sprint presses counted when the body last read them.
  presses: u8,
  is_on: bool,
}

impl MovementSprint {
  /// Returns whether sprinting is toggled on.
  pub fn is_on(&self) -> bool {
    self.is_on
  }

  /// Takes the presses `input` counted since the last read, each one turning the toggle over.
  pub(crate) fn take_presses(&mut self, input: &MovementInputState) {
    let presses: u8 = input.get_sprint_presses().wrapping_sub(self.presses);

    self.presses = input.get_sprint_presses();
    self.is_on ^= presses % 2 == 1;
  }

  /// Turns sprinting off, as stopping does; the next press turns it on.
  pub(crate) fn stop(&mut self) {
    self.is_on = false;
  }
}
