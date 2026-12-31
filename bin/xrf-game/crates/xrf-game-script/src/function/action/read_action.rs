use xrf_game_expression::ExpressionEntity;

use crate::function::action::bound_action::BoundAction;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;

/// Action read from a definition.
pub(crate) struct ReadAction {
  pub(crate) run: Box<BoundAction>,
  /// State machine it has enter a state, if it moves one.
  pub(crate) entry: Option<StateMachineEntry>,
  /// Entities its parameters name.
  pub(crate) entities: Vec<ExpressionEntity>,
  /// Event it emits, if it emits one.
  pub(crate) emitted: Option<EmitEventAction>,
}
