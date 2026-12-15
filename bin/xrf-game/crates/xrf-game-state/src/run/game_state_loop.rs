use std::time::Instant;

use xrf_error::XrfResult;
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStepper};

use crate::state::game_state::GameState;

impl GameState {
  /// Starts the loop stepping this state from `tick` at the game's rate in `session`, its first step due now: a new
  /// game's from tick 0, a saved one's from its own tick. Every run starts its loop here, windowed or not.
  ///
  /// # Errors
  ///
  /// Returns an error when the loop thread cannot be started.
  pub fn start_loop(self, tick: u64, session: LoopSession<Self>) -> XrfResult<GameLoop<Self>> {
    let mut clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

    // A saved game steps on from its own tick, due now.
    clock.slip(tick, Instant::now());

    GameLoop::start(LoopStepper::at(clock.get_step(), tick, self), clock, session)
  }
}
