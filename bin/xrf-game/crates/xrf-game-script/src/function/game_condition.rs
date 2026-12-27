use xrf_game_definition::DefinitionPart;

use crate::api::game_query_context::GameQueryContext;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::world::in_state_condition::InStateCondition;

/// Condition asked of an object or of the world, declared on the struct of its parameters.
///
/// The struct's doc comment is the function's description, and each field's is the parameter's. A condition reads the
/// game and never changes it or draws, so asking twice in a tick answers alike.
pub trait GameCondition: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  /// Returns the state of a state machine it asks for, whose change wakes what waits for the condition; `None` for one
  /// that asks for none.
  fn get_state(&self) -> Option<&InStateCondition> {
    None
  }

  /// Returns whether the condition holds for `subject`; false when the object lacks what is asked about.
  fn holds(&self, context: &GameQueryContext<'_>, subject: Self::Subject) -> bool;
}
