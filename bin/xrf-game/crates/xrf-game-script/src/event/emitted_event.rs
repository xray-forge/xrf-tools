use std::time::Duration;

use xrf_game_expression::ExpressionFields;
use xrf_game_serialization::StateSerialize;

use crate::event::declaration::event_id::EventId;
use crate::logic::wake::logic_time::LogicTime;

/// Event that an action or a script emitted, which waits to be told.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub struct EmittedEvent {
  #[state(required)]
  pub event: EventId,
  pub fields: ExpressionFields,
  /// Tick at which it is told without a delay, the one after it was emitted.
  pub due: u64,
  /// Time of play from when it was emitted until it is told.
  pub delay: Duration,
}

impl EmittedEvent {
  /// Largest number of them that wait, delayed ones among them, past which none is emitted, so rules that emit more
  /// than they hear cannot fill the memory. Content that ends stays far below it.
  pub const MAX_WAITING: usize = 1024;

  /// Returns the tick at which it is told, in ticks of `step`.
  pub fn find_end(&self, step: Duration) -> u64 {
    self.due.saturating_add(LogicTime::count_ticks(self.delay, step) - 1)
  }
}
