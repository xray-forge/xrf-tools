use xrf_definition::DefinitionNames;
use xrf_game_definition::{DefinitionArgumentIssue, DefinitionArguments};
use xrf_game_expression::{ExpressionScope, ExpressionType};

use crate::function::expression::game_function_call::GameFunctionCall;

/// Way a condition calls a function.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameFunctionBinding {
  /// Type of the answer.
  pub(crate) r#type: ExpressionType,
  /// Reads the arguments of a call into the function's struct.
  pub(crate) bind: fn(
    DefinitionArguments<'_>,
    &DefinitionNames,
    ExpressionScope<'_>,
  ) -> Result<GameFunctionCall, Vec<DefinitionArgumentIssue>>,
}
