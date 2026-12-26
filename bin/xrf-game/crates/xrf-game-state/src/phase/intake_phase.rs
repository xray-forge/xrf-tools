use crate::state::game_state::GameState;

impl GameState {
  /// Opens the tick, checking in debug builds that publish left the channels empty.
  pub(crate) fn step_intake(&mut self) {
    debug_assert!(self.channels.is_empty(), "the last tick left its channels filled");
  }
}
