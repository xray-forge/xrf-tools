use xrf_game_definition::{DefinitionPart, DefinitionValue};

use crate::api::game_object_api::GameObjectApi;
use crate::function::declaration::game_function_subject::GameFunctionSubject;

/// Value read from an object or from the world, declared on the struct of its parameters, as a
/// [`crate::GameCondition`] is.
pub trait GameValueQuery: DefinitionPart {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  type Value: DefinitionValue;

  /// Returns the value for `subject`, or `None` when it has none.
  fn find(&self, api: &GameObjectApi<'_>, subject: Self::Subject) -> Option<Self::Value>;
}
