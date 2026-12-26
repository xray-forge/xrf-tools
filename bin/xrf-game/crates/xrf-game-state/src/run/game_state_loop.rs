use std::time::Instant;

use xrf_error::XrfResult;
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStepper};

use crate::state::game_state::GameState;

impl GameState {
  /// Starts the loop stepping this state in `session` at the game's rate, its first step due now.
  ///
  /// `tick` is 0 for a new game and the saved tick for a loaded one.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub fn start_loop(self, tick: u64, session: LoopSession<Self>) -> XrfResult<GameLoop<Self>> {
    let mut clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

    clock.slip(tick, Instant::now());

    GameLoop::start(LoopStepper::at(clock.get_step(), tick, self), clock, session)
  }
}
