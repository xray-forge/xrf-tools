use std::time::Duration;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::record::loop_round_trip::LoopRoundTrip;
use crate::snapshot::loop_frame::LoopFrame;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::timing::loop_spans::LoopSpans;

/// Game state and its fixed step: a pure function of the state and each tick's commands, with no clock, so tests step
/// it as the thread does.
#[derive(Clone, Debug)]
pub struct LoopStepper<S> {
  time: LoopTime,
  state: S,
  /// Loads put in place since the stepper was made (`restore`), which its frames carry.
  restores: u64,
  /// Times the state was put back from outside since the stepper was made: each load (`restore`) and each round trip
  /// (`round_trip`), whatever came back. Subscriptions key on it, since what comes back carries no change stamps.
  replacements: u64,
}

impl<S: LoopState> LoopStepper<S> {
  /// Creates the stepper with `state` at tick 0 and step `step`.
  pub fn new(step: Duration, state: S) -> Self {
    Self::at(step, 0, state)
  }

  /// Creates the stepper with `state` at `tick` and step `step`, as a loaded game steps on from the tick it was saved
  /// at.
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

  /// Returns the loads put in place since the stepper was made, which its frames carry: a change means the state was
  /// replaced rather than stepped.
  pub fn get_restores(&self) -> u64 {
    self.restores
  }

  /// Returns the times the state was put back from outside, by a load or a round trip: a change means the state may
  /// hold the same rows under other change stamps, so nothing keyed on them still stands.
  pub fn get_replacements(&self) -> u64 {
    self.replacements
  }

  /// Applies the commands that arrived since the last tick, in order, and advances one step, returning the step's
  /// events. Command outcomes are not returned and spans are not timed.
  ///
  /// # Errors
  ///
  /// Returns the step's fault; the tick does not advance.
  pub fn step(&mut self, commands: impl IntoIterator<Item = S::Command>) -> XrfResult<Vec<S::Event>> {
    self.step_timed(commands, LoopSpans::untimed())
  }

  /// Steps as `step` does, timing the state's spans through `spans`; the result is the same either way.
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

  /// Steps as `step_timed` does, passing each command's outcome to `answer` in order before stepping. Refused commands
  /// still count as taken by the tick. Every command and every system step is followed by the state's
  /// `apply_deferred`, and each system is timed as its span, inside a profiler zone of the span's name.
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

    for command in commands {
      answer(self.state.apply(command));
      self.state.apply_deferred();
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

  /// Replaces the state between two ticks with what `load` makes of it, then moves the loop to `tick`, the tick the
  /// state was saved at, so it steps on as it did then, and returns what `load` made; its frames count the load. A
  /// refused load leaves the tick and the count where they were.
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

  /// Runs `round_trip` on the state at the tick it stands at, which stays where it is whatever comes back. It counts as
  /// a replacement, not a load: its frames do not tell it apart.
  ///
  /// # Errors
  ///
  /// Returns `round_trip`'s error.
  pub fn round_trip(&mut self, round_trip: &mut dyn LoopRoundTrip<S>) -> XrfResult<()> {
    self.replacements += 1;

    round_trip.round_trip(self.time.tick, &mut self.state)
  }

  /// Returns the frame presentation reads of the current state.
  pub fn get_frame(&self) -> LoopFrame<S::Frame> {
    LoopFrame {
      tick: self.time.tick,
      restores: self.restores,
      state: self.state.get_frame(),
    }
  }
}
