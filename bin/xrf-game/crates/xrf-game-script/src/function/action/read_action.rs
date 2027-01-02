use xrf_game_expression::ExpressionRead;

use crate::function::action::bound_action::BoundAction;
use crate::function::action::game_action_requirement::GameActionRequirement;

/// Action read from a definition.
pub(crate) struct ReadAction {
  pub(crate) run: Box<BoundAction>,
  /// What its parameters read.
  pub(crate) reads: Vec<ExpressionRead>,
  /// What it needs the definition it names to be.
  pub(crate) requirement: Option<GameActionRequirement>,
}
