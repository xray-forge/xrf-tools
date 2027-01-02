use xrf_game_expression::ExpressionFields;

use crate::logic::logic_event::LogicEvent;
use crate::logic::trace::logic_cause::LogicCause;

/// Wake of a rule or a transition in a tick.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LogicWake {
  pub(crate) cause: LogicCause,
  /// What the event that woke it tells.
  pub(crate) fields: ExpressionFields,
  /// Place of that event among the tick's, or `None` for one that no event woke.
  pub(crate) event: Option<u64>,
}

impl LogicWake {
  /// Creates the wake by `cause`, which is no event.
  pub(crate) fn new(cause: LogicCause) -> Self {
    Self {
      cause,
      fields: ExpressionFields::default(),
      event: None,
    }
  }

  /// Returns the wake by each of a tick's `events`, with the event.
  pub(crate) fn list(events: &[LogicEvent]) -> impl Iterator<Item = (&LogicEvent, Self)> {
    events.iter().zip(0..).map(|(told, place)| {
      (
        told,
        Self {
          cause: LogicCause::Event(told.event),
          fields: told.fields.clone(),
          event: Some(place),
        },
      )
    })
  }
}
