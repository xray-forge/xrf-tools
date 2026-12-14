use crate::state::game_state::GameState;

impl GameState {
  /// Opens the tick. Publish emptied the channels as the last tick ended, so the tick's phases read only what this
  /// tick's phases write.
  pub(crate) fn step_intake(&mut self) {
    debug_assert!(self.channels.is_empty(), "the last tick left its channels filled");
  }
}
