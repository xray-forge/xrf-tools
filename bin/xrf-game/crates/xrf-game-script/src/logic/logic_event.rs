use xrf_game_expression::ExpressionRoles;
use xrf_game_serialization::StateSerialize;

use crate::event::declaration::event_id::EventId;

/// Event as rules and state machines hear it: which one, and the entities it concerns.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub struct LogicEvent {
  #[state(required)]
  pub event: EventId,
  /// Some of the roles that the event declares.
  pub roles: ExpressionRoles,
}
