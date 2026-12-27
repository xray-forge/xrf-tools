use xrf_game_definition::DefinitionPart;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_value::GameFunctionValue;
use crate::function::expression::game_function_read::GameFunctionRead;

/// Value read from an object or from the world, declared on the struct of its parameters, as a
/// [`crate::GameCondition`] is.
pub trait GameValueQuery: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  type Value: GameFunctionValue;

  /// Returns what it reads that tells of its changes, which wake what waits for a condition on it; `None` when nothing
  /// does, so such a condition must be evaluated at a time or an event.
  fn get_read(&self) -> Option<GameFunctionRead> {
    None
  }

  /// Returns the value for `subject`, or `None` when it has none.
  fn find(&self, context: &GameQueryContext<'_>, subject: Self::Subject) -> Option<Self::Value>;
}
