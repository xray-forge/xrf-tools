use xrf_game_expression::ExpressionRoles;

use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::wake::logic_wake::LogicWake;

/// Change of a tick, with what tools are told of it and the entities that a condition woken by it may name.
pub(crate) struct LogicWoken {
  pub(crate) wake: LogicWake,
  pub(crate) cause: LogicCause,
  pub(crate) roles: ExpressionRoles,
}

impl LogicWoken {
  /// Creates a change that concerns no entity a condition may name.
  pub(crate) fn new(wake: LogicWake, cause: LogicCause) -> Self {
    Self {
      wake,
      cause,
      roles: ExpressionRoles::default(),
    }
  }
}
