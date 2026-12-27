use xrf_game_definition::DefinitionPart;

use crate::api::game_object_api::GameObjectApi;
use crate::function::declaration::game_function_subject::GameFunctionSubject;

/// Change made to an object or to the world, declared on the struct of its parameters, as a [`crate::GameCondition`]
/// is.
pub trait GameAction: DefinitionPart {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  /// Changes `subject`; `false` when it cannot take the change, which then changes nothing.
  fn run(&self, api: &mut GameObjectApi<'_>, subject: Self::Subject) -> bool;
}
