use std::time::Duration;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::snapshot::loop_frame::LoopFrame;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::timing::loop_spans::LoopSpans;

/// Game state with its fixed step, which depends only on the state and each tick's commands and reads no clock.
#[derive(Clone, Debug)]
pub struct LoopStepper<S> {
  time: LoopTime,
  state: S,
  /// Loads put in place since the stepper was created (`restore`), carried by its frames.
  restores: u64,
  /// Times a load (`restore`) or a round trip (`round_trip`) replaced the state, failed round trips included.
  ///
  /// Subscriptions compare it, since a replaced state carries no change stamps.
  replacements: u64,
}

impl<S: LoopState> LoopStepper<S> {
  /// Creates the stepper with `state` at tick 0 and step `step`.
  pub fn new(step: Duration, state: S) -> Self {
    Self::at(step, 0, state)
  }

  /// Creates the stepper with `state` at `tick` and step `step`, as for a loaded game.
  pub fn at(step: Duration, tick: u64, state: S) -> Self {
    Self {
      time: LoopTime { tick, step },
      state,
      restores: 0,
      replacements: 0,
    }
  }

  pub fn get_time(&self) -> &LoopTime {
    &self.time
  }

  pub fn get_state(&self) -> &S {
    &self.state
  }

  /// Returns the number of loads put in place since the stepper was created.
  ///
  /// A change means the state was replaced rather than stepped.
  pub fn get_restores(&self) -> u64 {
    self.restores
  }

  /// Returns how many times a load or a round trip replaced the state.
  ///
  /// After a change the same rows may carry other change stamps, so nothing keyed on the stamps is valid.
  pub fn get_replacements(&self) -> u64 {
    self.replacements
  }

  /// Applies `commands` in order, advances one step and returns the step's events.
  ///
  /// Command outcomes are dropped and spans are not timed.
  ///
  /// # Errors
  ///
  /// Returns the step's fault; the tick does not advance.
  pub fn step(&mut self, commands: impl IntoIterator<Item = S::Command>) -> XrfResult<Vec<S::Event>> {
    self.step_timed(commands, LoopSpans::untimed())
  }

  /// Steps as `step` does and times the state's spans through `spans`, which does not change the result.
  ///
  /// # Errors
  ///
  /// Returns the step's fault; the tick does not advance.
  pub fn step_timed(
    &mut self,
    commands: impl IntoIterator<Item = S::Command>,
    spans: LoopSpans<'_>,
  ) -> XrfResult<Vec<S::Event>> {
    self.step_answered(commands, spans, drop)
  }

  /// Steps as `step_timed` does, passing each command's outcome to `answer` in order before the systems step.
  ///
  /// A refused command still counts as taken by the tick. The state's `apply_deferred` runs after every command and
  /// every system step. Each system is timed as its span, inside a profiler zone of the span's name.
  ///
  /// # Errors
  ///
  /// Returns the step's fault; the tick does not advance.
  pub fn step_answered(
    &mut self,
    commands: impl IntoIterator<Item = S::Command>,
    mut spans: LoopSpans<'_>,
    mut answer: impl FnMut(LoopOutcome<S::Error>),
  ) -> XrfResult<Vec<S::Event>> {
    xrf_profiler::scope!("loop step");

    let mut events: Vec<S::Event> = Vec::new();

    {
      xrf_profiler::scope!("apply commands");

      for command in commands {
        answer(self.state.apply(command));
        self.state.apply_deferred();
      }
    }

    for (place, system) in S::SYSTEMS.iter().enumerate() {
      {
        let _timed = spans.time(place);
        let _zone = xrf_profiler::Scope::enter(S::get_span(*system).get_name());

        self.state.step_system(*system, &self.time, &mut events)?;
      }

      self.state.apply_deferred();
    }

    self.time = self.time.next();

    Ok(events)
  }

  /// Replaces the state with what `load` makes of it, moves the loop to `tick`, where that state was saved, and returns
  /// the result of `load`.
  ///
  /// Later frames count the load. A refused load leaves the tick and the count unchanged.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error.
  pub fn restore<R>(&mut self, tick: u64, load: impl FnOnce(&mut S) -> XrfResult<R>) -> XrfResult<R> {
    let loaded: R = load(&mut self.state)?;

    self.time = LoopTime {
      tick,
      step: self.time.step,
    };
    self.restores += 1;
    self.replacements += 1;

    Ok(loaded)
  }

  /// Runs `round_trip` on the state without moving the tick.
  ///
  /// It counts as a replacement but not as a load, so frames do not show it.
  ///
  /// # Errors
  ///
  /// Returns `round_trip`'s error.
  pub fn round_trip(&mut self, round_trip: &mut dyn LoopRoundTrip<S>) -> XrfResult<()> {
    self.replacements += 1;

    round_trip.round_trip(self.time.tick, &mut self.state)
  }

  /// Returns the frame of the current state for presentation.
  pub fn get_frame(&self) -> LoopFrame<S::Frame> {
    LoopFrame {
      tick: self.time.tick,
      restores: self.restores,
      state: self.state.get_frame(),
    }
  }
}
