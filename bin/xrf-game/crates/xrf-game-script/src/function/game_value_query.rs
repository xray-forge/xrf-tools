use xrf_game_definition::DefinitionPart;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_value::GameFunctionValue;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::value::script_object_type::ScriptObjectType;

/// Value read from an object or from the world, declared on the struct of its parameters, as a
/// [`crate::GameCondition`] is.
pub trait GameValueQuery: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  /// Type of all the objects it takes, where it is called on one. The widest one when they have no type of their own.
  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::GameObject;

  type Value: GameFunctionValue;

  /// Whether an object of [`Self::SUBJECT_TYPE`] that is in the game may have no value, so that a script must check the
  /// answer.
  const IS_OPTIONAL: bool;

  /// Returns what the answer depends on, beside the subject. A part of the world that tells of its changes lets a rule
  /// wait for a condition on it.
  fn get_read(&self) -> GameFunctionRead;

  /// Returns the value for `subject`, or `None` when it has none: always for one that is gone or of another type.
  fn find(&self, context: &GameQueryContext<'_>, subject: Self::Subject) -> Option<Self::Value>;
}
