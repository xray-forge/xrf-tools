use std::convert::Infallible;

use xrf_error::{XrfError, XrfResult};

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::state::loop_system::LoopSystem;
use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_spans::LoopSpans;

/// Composition root with a speed and one system, which it passes the speed each step.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TestState {
  pub speed: f32,
  pub counter: TestCounter,
}

/// System that adds sent numbers and advances its value by the given speed, recording seen ticks; when told to fail,
/// its next step faults.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TestCounter {
  pub value: f32,
  pub ticks: Vec<u64>,
  pub is_failing: bool,
}

/// Test state command; `Refuse` is always refused without change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TestCommand {
  Add(f32),
  SetSpeed(f32),
  Fail,
  Refuse,
}

/// Published test state value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TestFrame(pub f32);

impl LoopSystem for TestCounter {
  type Command = f32;
  type Refusal = Infallible;
  type Context<'a> = &'a f32;

  fn apply(&mut self, value: f32) -> LoopOutcome<Infallible> {
    self.value += value;

    LoopOutcome::Taken
  }

  fn step(&mut self, time: &LoopTime, speed: &f32) -> XrfResult<()> {
    if self.is_failing {
      return Err(XrfError::new_unexpected_error("the counter was told to fail"));
    }

    self.value += speed;
    self.ticks.push(time.tick);

    Ok(())
  }
}

impl TestState {
  /// Counter step, the only timed span.
  pub(crate) const COUNTER: LoopSpan = LoopSpan::new(0, "counter");

  /// Refusal reason of `TestCommand::Refuse`.
  pub(crate) const REFUSAL: &'static str = "the test state refuses this command";
}

impl LoopState for TestState {
  type Command = TestCommand;
  type Frame = TestFrame;
  /// Value after each step, sent every step.
  type Event = f32;
  type Refusal = String;

  const SPANS: &'static [LoopSpan] = &[Self::COUNTER];

  fn apply(&mut self, command: TestCommand) -> LoopOutcome<String> {
    match command {
      TestCommand::Add(value) => return self.counter.apply(value).map_refusal(|never| match never {}),
      TestCommand::SetSpeed(speed) => self.speed = speed,
      TestCommand::Fail => self.counter.is_failing = true,
      TestCommand::Refuse => return LoopOutcome::Refused(String::from(Self::REFUSAL)),
    }

    LoopOutcome::Taken
  }

  fn step(&mut self, time: &LoopTime, events: &mut Vec<f32>, spans: &mut LoopSpans<'_>) -> XrfResult<()> {
    {
      let _timed = spans.time(Self::COUNTER);

      self.counter.step(time, &self.speed)?;
    }
    events.push(self.counter.value);

    Ok(())
  }

  fn get_frame(&self) -> TestFrame {
    TestFrame(self.counter.value)
  }
}
