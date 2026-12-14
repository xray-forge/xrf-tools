use std::convert::Infallible;
use std::time::Duration;

use xrf_error::XrfResult;

use crate::clock::loop_time::LoopTime;
use crate::loop_stepper::LoopStepper;
use crate::state::loop_outcome::LoopOutcome;
use crate::state::loop_state::LoopState;
use crate::state::loop_system::LoopSystem;
use crate::timing::loop_span::LoopSpan;

/// System whose commands and step defer notes, keeping every note handed back and what it had when it last stepped.
#[derive(Debug, Default)]
struct TestNotes {
  /// Note its step defers, if any.
  note: Option<&'static str>,
  seen: Vec<&'static str>,
  seen_when_stepped: Vec<&'static str>,
}

/// Names a system of [`TestNotesState`].
#[derive(Clone, Copy, Debug)]
enum TestNotesSystem {
  First,
  Second,
}

/// Composition root of two note systems, deferring their notes until the loop asks it to hand them on.
#[derive(Debug, Default)]
struct TestNotesState {
  deferred: Vec<&'static str>,
  first: TestNotes,
  second: TestNotes,
}

impl LoopSystem for TestNotes {
  type Command = &'static str;
  type Error = Infallible;
  type CommandContext<'a> = &'a mut Vec<&'static str>;
  type Context<'a> = &'a mut Vec<&'static str>;
  type Deferred = Vec<&'static str>;

  fn apply(&mut self, note: &'static str, deferred: &mut Vec<&'static str>) -> LoopOutcome<Infallible> {
    deferred.push(note);

    LoopOutcome::Taken
  }

  fn step(&mut self, _: &LoopTime, deferred: &mut Vec<&'static str>) -> XrfResult<()> {
    deferred.extend(self.note);
    self.seen_when_stepped.clone_from(&self.seen);

    Ok(())
  }

  fn apply_deferred(&mut self, deferred: &Vec<&'static str>) {
    self.seen.extend(deferred);
  }
}

impl LoopState for TestNotesState {
  type Command = &'static str;
  type Frame = ();
  type Event = ();
  type Error = String;
  type System = TestNotesSystem;

  const SYSTEMS: &'static [TestNotesSystem] = &[TestNotesSystem::First, TestNotesSystem::Second];

  fn get_span(system: TestNotesSystem) -> LoopSpan {
    match system {
      TestNotesSystem::First => LoopSpan::new("first"),
      TestNotesSystem::Second => LoopSpan::new("second"),
    }
  }

  fn apply(&mut self, note: &'static str) -> LoopOutcome<String> {
    self
      .first
      .apply(note, &mut self.deferred)
      .map_error(|never| match never {})
  }

  fn step_system(&mut self, system: TestNotesSystem, time: &LoopTime, _: &mut Vec<()>) -> XrfResult<()> {
    match system {
      TestNotesSystem::First => self.first.step(time, &mut self.deferred),
      TestNotesSystem::Second => self.second.step(time, &mut self.deferred),
    }
  }

  fn apply_deferred(&mut self) {
    let deferred: Vec<&'static str> = std::mem::take(&mut self.deferred);
    let Self {
      deferred: _,
      first,
      second,
    } = self;

    first.apply_deferred(&deferred);
    second.apply_deferred(&deferred);
  }

  fn get_frame(&self) {}
}

#[test]
fn hands_what_a_command_and_an_earlier_system_deferred_to_a_later_system_within_the_tick() {
  let mut stepper: LoopStepper<TestNotesState> = LoopStepper::new(
    Duration::from_millis(10),
    TestNotesState {
      first: TestNotes {
        note: Some("stepped"),
        ..TestNotes::default()
      },
      ..TestNotesState::default()
    },
  );

  stepper.step(["commanded"]).expect("a step");

  let state: &TestNotesState = stepper.get_state();

  // The first system stepped with the command handed on; the second with the first's step too.
  assert_eq!(state.first.seen_when_stepped, ["commanded"]);
  assert_eq!(state.second.seen_when_stepped, ["commanded", "stepped"]);
  assert_eq!(state.second.seen, ["commanded", "stepped"]);
  assert!(state.deferred.is_empty(), "nothing left after the tick");
}
