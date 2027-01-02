use std::time::Duration;

use xrf_game_effects::EffectTime;
use xrf_game_loop::LoopTime;
use xrf_game_script::{LogicMoment, LogicTime};
use xrf_game_serialization::StateSerialize;

use crate::time::game_clock::GameClock;
use crate::time::game_time_command::GameTimeCommand;
use crate::time::game_time_error::GameTimeError;

/// Game time: whole game milliseconds since the start, as X-Ray keeps it, and the day clock. The loop itself counts
/// only ticks.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct GameTime {
  clock: GameClock,
  /// Game milliseconds since the start.
  elapsed: u64,
  /// Loop tick that changes made now belong to: within a step, its own up to the last system; between steps, the next,
  /// which also takes the commands.
  tick: u64,
  /// Length of a loop tick at the last step; zero before the first.
  #[state(
    transient = "the loop's tick length, alike for every state one loop steps and told again at its next \
                           step, so no part of the game"
  )]
  step: Duration,
  /// Game milliseconds at the end of the last step, before commands moved the clock.
  #[state(transient = "what `elapsed` is between two steps, which is when a game is saved")]
  last: u64,
}

impl GameTime {
  /// Creates the time of a starting game with the day clock `clock`.
  pub(crate) fn new(clock: GameClock) -> Self {
    Self {
      clock,
      elapsed: 0,
      tick: 0,
      step: Duration::ZERO,
      last: 0,
    }
  }

  /// Returns the loop tick that changes made now belong to.
  pub(crate) fn get_tick(&self) -> u64 {
    self.tick
  }

  /// Returns the loop tick that changes made now belong to, with the tick length.
  pub(crate) fn get_loop_time(&self) -> LoopTime {
    LoopTime {
      tick: self.tick,
      step: self.step,
    }
  }

  /// Moves on to the tick after the one of `time`, whose step is over.
  pub(crate) fn end_step(&mut self, time: &LoopTime) {
    self.tick = time.tick + 1;
    self.last = self.elapsed;
  }

  /// Goes on from a save in the loop of `other`, the time this one replaces, whose tick length it takes.
  pub(crate) fn resume(&mut self, other: &Self) {
    self.step = other.step;
    self.last = self.elapsed;
  }

  /// Returns the moment of the loop's `time` on both clocks that effects run on.
  pub fn get_effect_time(&self, time: &LoopTime) -> EffectTime {
    EffectTime {
      simulation: *time,
      game: self.elapsed,
    }
  }

  /// Returns the time at which the logic runs the tick `tick` of length `step`.
  pub(crate) fn get_logic_time(&self, tick: u64, step: Duration) -> LogicTime {
    LogicTime {
      now: LogicMoment {
        tick,
        game_time: self.elapsed,
      },
      last_game_time: self.last,
      step,
    }
  }

  pub(crate) fn get_clock(&self) -> &GameClock {
    &self.clock
  }

  /// Returns game milliseconds since the start.
  pub fn get_elapsed(&self) -> u64 {
    self.elapsed
  }

  /// Returns the game milliseconds in one loop tick; zero before the first step.
  pub fn get_elapsed_per_tick(&self) -> u64 {
    self.get_elapsed_over(self.step)
  }

  /// Returns game seconds since midnight.
  pub fn get_time_of_day(&self) -> f32 {
    self.clock.get_time_of_day(self.elapsed as f64 / 1000.0)
  }

  /// Advances by the game time a simulated `step` covers at the clock factor.
  pub(crate) fn advance(&mut self, step: Duration) {
    self.elapsed = self.elapsed.saturating_add(self.get_elapsed_over(step));
  }

  /// Returns the game milliseconds in a simulated `step` at the clock factor, rounded; exact at 10 ms ticks and factor
  /// ten.
  fn get_elapsed_over(&self, step: Duration) -> u64 {
    let game: f64 = step.as_secs_f64() * f64::from(self.clock.factor) * 1000.0;

    game.round() as u64
  }

  /// Applies a new time factor from now on, or advances to a time of day. Refuses a factor that is not finite and above
  /// zero.
  ///
  /// # Errors
  ///
  /// Returns the refused factor, and changes nothing.
  pub fn apply(&mut self, command: GameTimeCommand) -> Result<(), GameTimeError> {
    match command {
      GameTimeCommand::SetFactor { factor } if !(factor.is_finite() && factor > 0.0) => {
        return Err(GameTimeError::Factor { factor });
      }
      GameTimeCommand::SetFactor { factor } => self.clock.factor = factor,
      GameTimeCommand::AdvanceTo { time_of_day } => {
        let day: u64 = u64::from(GameClock::DAY_MILLISECONDS);
        let now: u64 = (self.clock.get_start_milliseconds() + self.elapsed) % day;
        let ahead: u64 = (u64::from(time_of_day) % day + day - now) % day;

        self.elapsed = self.elapsed.saturating_add(ahead);
      }
    }

    Ok(())
  }

  /// Advances the game's milliseconds by the tick's step and keeps the step's length. The tick stays until
  /// [`Self::end_step`], as later systems of the same step still change the state.
  pub fn step(&mut self, time: &LoopTime) {
    self.advance(time.step);
    self.step = time.step;
  }
}
