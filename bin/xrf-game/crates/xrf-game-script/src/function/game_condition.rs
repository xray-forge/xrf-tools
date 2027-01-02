use xrf_game_definition::DefinitionPart;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::expression::game_function_read::GameFunctionRead;
use crate::value::script_object_type::ScriptObjectType;

/// Condition asked of an object or of the world, declared on the struct of its parameters.
///
/// The struct's doc comment is the function's description, and each field's is the parameter's. A condition reads the
/// game and never changes it or draws, so asking twice in a tick answers alike.
pub trait GameCondition: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  /// Type of all the objects it takes, where it is called on one. The widest one when they have no type of their own.
  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::GameObject;

  /// Returns what the answer depends on, beside the subject. A part of the world that tells of its changes lets a rule
  /// wait for a condition on it.
  fn get_read(&self) -> GameFunctionRead;

  /// Returns whether the condition holds for `subject`; false when the object lacks what is asked about.
  fn holds(&self, context: &GameQueryContext<'_>, subject: Self::Subject) -> bool;
}
