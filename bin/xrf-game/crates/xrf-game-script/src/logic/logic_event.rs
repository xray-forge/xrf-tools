use xrf_game_expression::ExpressionFields;

use crate::event::declaration::event_id::EventId;

/// Event as rules and state machines hear it: which one, and what it tells.
#[derive(Clone, Debug, PartialEq)]
pub struct LogicEvent {
  pub event: EventId,
  /// Values of its fields, without those that hold nothing.
  pub fields: ExpressionFields,
}
