use xrf_game_definition::DefinitionPart;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;

/// Condition asked of an object, declared on the struct of its parameters.
///
/// The struct's doc comment is the function's description, and each field's is the parameter's. A condition reads the
/// game and never changes it or draws, so asking twice in a tick answers alike.
pub trait GameCondition: DefinitionPart {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  /// Returns whether the condition holds for `subject`; false when the object lacks what is asked about.
  fn holds(&self, api: &GameObjectApi<'_>, subject: ObjectId) -> bool;
}
