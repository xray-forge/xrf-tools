use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::DefinitionReference;
use xrf_game_facts::FactKind;

use crate::event::declaration::event_kind::EventKind;

/// Trigger that a transition of a state machine waits for.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitionTrigger {
  /// Nothing but its condition: it is evaluated as the state is entered and as what the condition reads changes.
  Condition,
  /// A change of one of these facts.
  Changed(Vec<DefinitionReference<FactKind>>),
  /// This much time in the state, then its condition as for [`Self::Condition`].
  After(Duration),
  /// Each end of this much time in the state.
  Interval(Duration),
  /// An event, whose entities the transition is evaluated for.
  Event(DefinitionReference<EventKind>),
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
    every: Option<f32>,
  ) -> Result<Self, String> {
    let count = |seconds: f32| {
      Duration::try_from_secs_f32(seconds).map_err(|error| format!("cannot wait for {seconds} seconds: {error}"))
    };

    match (changed.is_empty(), event, after, every) {
      (false, None, None, None) => Ok(Self::Changed(changed)),
      (true, Some(event), None, None) => Ok(Self::Event(event)),
      (true, None, Some(seconds), None) => count(seconds).map(Self::After),
      (true, None, None, Some(seconds)) => count(seconds).map(Self::Interval),
      (true, None, None, None) => Ok(Self::Condition),
      _ => Err(String::from(
        "waits for more than one thing: write one of 'on', 'changed', 'after' and 'every'",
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
