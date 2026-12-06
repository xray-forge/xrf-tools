use crate::state::game_state::GameState;

impl GameState {
  /// Empties the tick's channels, so the tick's phases read only what this tick's phases write, whatever a faulted
  /// tick before left.
  pub(crate) fn step_intake(&mut self) {
    xrf_profiler::scope!("intake");

    self.channels.clear();
  }
}
