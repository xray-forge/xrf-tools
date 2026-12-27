use xrf_game_definition::DefinitionPart;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_value::GameFunctionValue;

/// Value read from an object or from the world, declared on the struct of its parameters, as a
/// [`crate::GameCondition`] is.
pub trait GameValueQuery: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  type Value: GameFunctionValue;

  /// Returns the value for `subject`, or `None` when it has none.
  fn find(&self, context: &GameQueryContext<'_>, subject: Self::Subject) -> Option<Self::Value>;
}
