use xrf_game_definition::DefinitionPart;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;

/// Change made to an object, declared on the struct of its parameters, as a [`crate::GameCondition`] is.
pub trait GameAction: DefinitionPart {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  /// Changes `subject`; `false` when the object cannot take the change, which then changes nothing.
  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> bool;
}
