use xrf_game_definition::{DefinitionPart, DefinitionValue};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;

/// Value read from an object, declared on the struct of its parameters, as a [`crate::GameCondition`] is.
pub trait GameValueQuery: DefinitionPart {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Value: DefinitionValue;

  /// Returns the value for `subject`, or `None` when the object has none.
  fn find(&self, api: &GameObjectApi<'_>, subject: ObjectId) -> Option<Self::Value>;
}
