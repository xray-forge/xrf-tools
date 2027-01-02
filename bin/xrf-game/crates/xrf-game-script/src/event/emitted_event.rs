use xrf_game_expression::ExpressionFields;
use xrf_game_serialization::StateSerialize;

use crate::event::declaration::event_id::EventId;

/// Event that an action or a script emitted, which waits to be told.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct EmittedEvent {
  #[state(required)]
  pub event: EventId,
  pub fields: ExpressionFields,
  /// Tick at which it is told.
  pub due: u64,
}

impl EmittedEvent {
  /// Largest number of them that wait, past which none is emitted, so rules that emit more than they hear cannot fill
  /// the memory. Content that ends stays far below it.
  pub const MAX_WAITING: usize = 1024;
}
