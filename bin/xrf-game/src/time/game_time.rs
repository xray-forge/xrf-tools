use std::time::Duration;

use xrf_error::XrfResult;
use xrf_game_loop::{LoopOutcome, LoopSystem, LoopTime};
use xrf_game_objects::{ObjectLifecycle, StateDigest, StateHasher};

use crate::time::game_clock::GameClock;
use crate::time::game_time_command::GameTimeCommand;
use crate::time::game_time_error::GameTimeError;

/// Game time kept in the game state, not the loop, which counts only ticks: whole game milliseconds since the start, as
/// X-Ray keeps it, and the day clock. Saves keep it, and sleep, loads and time factor changes set it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameTime {
  clock: GameClock,
  /// Game milliseconds since the game began.
  elapsed: u64,
  /// The loop's tick a command applied now lands at, the one after the last stepped, for writes that stamp a tick.
  tick: u64,
  /// How long the loop's ticks are, as its last step told it, for reads between steps that time by ticks; zero before
  /// the first step.
  step: Duration,
}

impl StateDigest for GameTime {
  fn digest(&self, hasher: &mut StateHasher) {
    // The tick length is the loop's, alike for every state one loop steps, so it is no part of the game.
    let Self {
      clock,
      elapsed,
      tick,
      step: _,
    } = self;

    clock.digest(hasher);
    elapsed.digest(hasher);
    tick.digest(hasher);
  }
}

impl GameTime {
  /// Creates the time of a starting game with its day run by `clock`.
  pub fn new(clock: GameClock) -> Self {
    Self {
      clock,
      elapsed: 0,
      tick: 0,
      step: Duration::ZERO,
    }
  }

  /// The loop's tick now, between two steps: the one the last step advanced to.
  pub fn get_tick(&self) -> u64 {
    self.tick
  }

  /// The loop's time now, between two steps: the tick a command lands at and the tick length, as a creature's motion
  /// is timed by.
  pub fn get_loop_time(&self) -> LoopTime {
    LoopTime {
      tick: self.tick,
      step: self.step,
    }
  }

  pub fn get_clock(&self) -> &GameClock {
    &self.clock
  }

  /// Returns game milliseconds since the start.
  pub fn get_elapsed(&self) -> u64 {
    self.elapsed
  }

  /// Returns game seconds since midnight.
  pub fn get_time_of_day(&self) -> f32 {
    self.clock.get_time_of_day(self.elapsed as f64 / 1000.0)
  }

  /// Advances by the game time a simulated `step` covers at the clock factor, rounded to the millisecond. Exact at Call
  /// of Pripyat 10 ms ticks and factor ten.
  pub fn advance(&mut self, step: Duration) {
    let game: f64 = step.as_secs_f64() * f64::from(self.clock.factor) * 1000.0;

    self.elapsed = self.elapsed.saturating_add(game.round() as u64);
  }
}

impl LoopSystem for GameTime {
  type Command = GameTimeCommand;
  type Error = GameTimeError;
  type CommandContext<'a> = ();
  type Context<'a> = ();
  type Deferred = ObjectLifecycle;

  /// Applies `command`: a new factor from now, or an advance to a time of day. A factor that is not a number above zero
  /// is refused and the factor is kept.
  fn apply(&mut self, command: GameTimeCommand, (): ()) -> LoopOutcome<GameTimeError> {
    match command {
      GameTimeCommand::SetFactor { factor } if !(factor.is_finite() && factor > 0.0) => {
        return LoopOutcome::Refused(GameTimeError::Factor { factor });
      }
      GameTimeCommand::SetFactor { factor } => self.clock.factor = factor,
      GameTimeCommand::AdvanceTo { time_of_day } => {
        let day: u64 = u64::from(GameClock::DAY_MILLISECONDS);
        let now: u64 = (self.clock.get_start_milliseconds() + self.elapsed) % day;
        let ahead: u64 = (u64::from(time_of_day) % day + day - now) % day;

        self.elapsed = self.elapsed.saturating_add(ahead);
      }
    }

    LoopOutcome::Taken
  }

  /// Advances by the tick's step, to the tick after it, keeping the step's length.
  fn step(&mut self, time: &LoopTime, (): ()) -> XrfResult<()> {
    self.advance(time.step);
    self.tick = time.tick + 1;
    self.step = time.step;

    Ok(())
  }

  /// Keeps nothing by object id.
  fn apply_deferred(&mut self, _: &ObjectLifecycle) {}
}
