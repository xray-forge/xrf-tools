use serde::Serialize;
use xrf_game_definition::DefinitionReference;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;
use crate::logic::wake::logic_clock::LogicClock;
use crate::logic::wake::logic_period::LogicPeriod;

/// Trigger that a transition of a state machine waits for.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionTrigger {
  /// Nothing but its condition: it is evaluated as the state is entered and as what the condition reads changes.
  Condition,
  /// A change of one of these facts.
  Changed(Vec<DefinitionReference<FactKind>>),
  /// This much time in the state, then its condition as for [`Self::Condition`].
  After(LogicPeriod),
  /// Each end of this much time in the state.
  Interval(LogicPeriod),
  /// An event, whose fields the transition reads.
  Event(DefinitionReference<EventKind>),
  /// The last of its state's objectives to be done.
  Objectives,
}

impl TransitionTrigger {
  /// Returns the one trigger given, or [`Self::Condition`] without any.
  ///
  /// # Errors
  ///
  /// Returns the reason it names more than one, or a time too long to count.
  pub(crate) fn read(
    event: Option<DefinitionReference<EventKind>>,
    changed: Vec<DefinitionReference<FactKind>>,
    after: Option<f32>,
    after_game: Option<f32>,
    every: Option<f32>,
    every_game: Option<f32>,
  ) -> Result<Self, String> {
    let wait = |clock: LogicClock, seconds: Option<f32>| seconds.map(|seconds| LogicPeriod::read(clock, seconds));
    let given: [Option<Result<Self, String>>; 6] = [
      event.map(|event| Ok(Self::Event(event))),
      (!changed.is_empty()).then_some(Ok(Self::Changed(changed))),
      wait(LogicClock::Play, after).map(|time| time.map(Self::After)),
      wait(LogicClock::Game, after_game).map(|time| time.map(Self::After)),
      wait(LogicClock::Play, every).map(|time| time.map(Self::Interval)),
      wait(LogicClock::Game, every_game).map(|time| time.map(Self::Interval)),
    ];
    let mut given = given.into_iter().flatten();

    match (given.next(), given.next()) {
      (None, _) => Ok(Self::Condition),
      (Some(trigger), None) => trigger,
      _ => Err(String::from(
        "waits for more than one thing: write one of 'on', 'changed', 'after', 'after_game', 'every' and 'every_game'",
      )),
    }
  }

  /// Returns the event it waits for, if it is one.
  pub(crate) fn get_event(&self) -> Option<&DefinitionReference<EventKind>> {
    match self {
      Self::Event(event) => Some(event),
      _ => None,
    }
  }

  /// Returns whether a change of what its condition reads wakes it.
  pub(crate) fn hears_changes(&self) -> bool {
    matches!(self, Self::Condition | Self::After(_))
  }
}
