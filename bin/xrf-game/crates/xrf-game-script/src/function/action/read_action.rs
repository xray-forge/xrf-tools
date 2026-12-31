use xrf_game_expression::ExpressionEntity;

use crate::function::action::bound_action::BoundAction;
use crate::function::world::emit_event_action::EmitEventAction;

/// Action read from a definition.
pub(crate) struct ReadAction {
  pub(crate) run: Box<BoundAction>,
  /// Name of the state machine it starts, if it starts one.
  pub(crate) started: Option<String>,
  /// Entities its parameters name.
  pub(crate) entities: Vec<ExpressionEntity>,
  /// Event it emits, if it emits one.
  pub(crate) emitted: Option<EmitEventAction>,
}
