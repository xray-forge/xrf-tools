use std::time::Duration;

use serde::Serialize;
use xrf_game_definition::DefinitionReference;
use xrf_game_expression::ExpressionRole;
use xrf_game_facts::FactKind;

use crate::event::script_event_kind::ScriptEventKind;
use crate::logic::state_machine::written::transition_when::TransitionWhen;

/// What a transition of a state machine waits for.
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
  Event(ScriptEventKind),
}

impl TransitionTrigger {
  /// Returns the trigger that `when` names.
  ///
  /// # Errors
  ///
  /// Returns the reason it names more than one, or a time too long to count.
  pub(crate) fn read(when: Option<TransitionWhen>) -> Result<Self, String> {
    let count = |seconds: f32| {
      Duration::try_from_secs_f32(seconds).map_err(|error| format!("cannot wait for {seconds} seconds: {error}"))
    };

    let Some(TransitionWhen {
      changed,
      event,
      after,
      every,
    }) = when
    else {
      return Ok(Self::Condition);
    };

    match (changed.is_empty(), event, after, every) {
      (false, None, None, None) => Ok(Self::Changed(changed)),
      (true, Some(event), None, None) => Ok(Self::Event(event)),
      (true, None, Some(seconds), None) => count(seconds).map(Self::After),
      (true, None, None, Some(seconds)) => count(seconds).map(Self::Interval),
      (true, None, None, None) => Err(String::from(
        "names nothing to wait for: write 'changed', 'event', 'after' or 'every'",
      )),
      _ => Err(String::from(
        "waits for more than one thing: write 'changed', 'event', 'after' or 'every'",
      )),
    }
  }

  /// Returns the roles of the entities a transition is evaluated for.
  pub(crate) fn get_roles(&self) -> &'static [ExpressionRole] {
    match self {
      Self::Event(event) => event.get_roles(),
      Self::Condition | Self::Changed(_) | Self::After(_) | Self::Interval(_) => &[],
    }
  }

  /// Returns whether a change of what its condition reads wakes it.
  pub(crate) fn hears_changes(&self) -> bool {
    matches!(self, Self::Condition | Self::After(_))
  }
}
