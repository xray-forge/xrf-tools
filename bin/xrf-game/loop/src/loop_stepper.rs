use std::time::Duration;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::feed::loop_frame::LoopFrame;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::timing::loop_spans::LoopSpans;

/// The game's state and the fixed step that moves it: a pure function of its state and the commands a tick takes,
/// with no clock of its own, so a test steps it as the thread does.
#[derive(Clone, Debug)]
pub struct LoopStepper<S> {
  time: LoopTime,
  state: S,
}

impl<S: LoopState> LoopStepper<S> {
  /// `state` at tick 0, stepping by `step`.
  pub fn new(step: Duration, state: S) -> Self {
    Self {
      time: LoopTime::new(step),
      state,
    }
  }

  pub fn get_time(&self) -> &LoopTime {
    &self.time
  }

  pub fn get_state(&self) -> &S {
    &self.state
  }

  /// Takes the commands that arrived since the last tick, in the order they arrived, and moves the state on a step,
  /// answering what the step told presentation; what the state made of each command is not answered, and its spans
  /// are not timed.
  ///
  /// # Errors
  ///
  /// Returns the fault the step met; the tick then stands where it was.
  pub fn step(&mut self, commands: impl IntoIterator<Item = S::Command>) -> XrfResult<Vec<S::Event>> {
    self.step_timed(commands, LoopSpans::untimed())
  }

  /// Steps as `step` does, the state's spans timed through `spans`; the state comes to the same however they are.
  ///
  /// # Errors
  ///
  /// Returns the fault the step met; the tick then stands where it was.
  pub fn step_timed(
    &mut self,
    commands: impl IntoIterator<Item = S::Command>,
    spans: LoopSpans<'_>,
  ) -> XrfResult<Vec<S::Event>> {
    self.step_answered(commands, spans, drop)
  }

  /// Steps as `step_timed` does, handing `answer` what the state made of each command, in the order it took them,
  /// before it steps; a refused command is taken by the tick all the same, its refusal the state's answer.
  ///
  /// # Errors
  ///
  /// Returns the fault the step met; the tick then stands where it was.
  pub fn step_answered(
    &mut self,
    commands: impl IntoIterator<Item = S::Command>,
    mut spans: LoopSpans<'_>,
    mut answer: impl FnMut(LoopOutcome<S::Refusal>),
  ) -> XrfResult<Vec<S::Event>> {
    xrf_profiler::scope!("loop step");

    let mut events: Vec<S::Event> = Vec::new();

    for command in commands {
      answer(self.state.apply(command));
    }

    self.state.step(&self.time, &mut events, &mut spans)?;
    self.time = self.time.next();

    Ok(events)
  }

  /// What presentation reads of the state as it stands.
  pub fn get_frame(&self) -> LoopFrame<S::Frame> {
    LoopFrame {
      tick: self.time.tick,
      state: self.state.get_frame(),
    }
  }
}
