use std::convert::Infallible;

use xrf_error::{XrfError, XrfResult};

use crate::clock::loop_time::LoopTime;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::state::loop_system::LoopSystem;
use crate::timing::loop_span::LoopSpan;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TestState {
  pub speed: f32,
  pub counter: TestCounter,
  pub begins_at_step: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct TestCounter {
  pub value: f32,
  pub ticks: Vec<u64>,
  pub is_failing: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TestCommand {
  Add(f32),
  SetSpeed(f32),
  Fail,
  Refuse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TestFrame(pub f32);

impl LoopSystem for TestCounter {
  type Command = f32;
  type Error = Infallible;
  type CommandContext<'a> = ();
  type Context<'a> = &'a f32;
  type Deferred = ();

  fn apply(&mut self, value: f32, (): ()) -> LoopOutcome<Infallible> {
    self.value += value;

    LoopOutcome::Taken
  }

  fn step(&mut self, time: &LoopTime, speed: &f32) -> XrfResult<()> {
    if self.is_failing {
      return Err(XrfError::internal("the counter was told to fail"));
    }

    self.value += speed;
    self.ticks.push(time.tick);

    Ok(())
  }

  fn apply_deferred(&mut self, (): &()) {}
}

impl TestState {
  pub(crate) const REFUSAL: &'static str = "the test state refuses this command";
}

impl LoopState for TestState {
  type Command = TestCommand;
  type Frame = TestFrame;
  type Event = f32;
  type Error = String;
  type System = ();

  const SYSTEMS: &'static [()] = &[()];

  fn get_span((): ()) -> LoopSpan {
    LoopSpan::new("counter")
  }

  fn apply(&mut self, command: TestCommand) -> LoopOutcome<String> {
    match command {
      TestCommand::Add(value) => return self.counter.apply(value, ()).map_error(|never| match never {}),
      TestCommand::SetSpeed(speed) => self.speed = speed,
      TestCommand::Fail => self.counter.is_failing = true,
      TestCommand::Refuse => return LoopOutcome::Refused(String::from(Self::REFUSAL)),
    }

    LoopOutcome::Taken
  }

  fn step_system(&mut self, (): (), time: &LoopTime, events: &mut Vec<f32>) -> XrfResult<()> {
    self.counter.step(time, &self.speed)?;
    events.push(self.counter.value);

    Ok(())
  }

  fn apply_deferred(&mut self) {}

  fn has_begun(&self) -> bool {
    !self.begins_at_step || self.counter.value != 0.0
  }

  fn get_frame(&self) -> TestFrame {
    TestFrame(self.counter.value)
  }
}
