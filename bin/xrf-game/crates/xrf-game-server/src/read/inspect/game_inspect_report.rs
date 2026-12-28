use xrf_game_objects::ObjectId;

use crate::read::game_object_reference::GameObjectReference;
use crate::read::inspect::game_inspect_object::GameInspectObject;

/// Result of an inspect read; the object is `None` when nothing is found by the reference.
#[derive(Clone, Debug, PartialEq)]
pub struct GameInspectReport {
  pub target: GameObjectReference,
  pub object: Option<GameInspectObject>,
}

impl GameInspectReport {
  /// Returns whether the read is of object `id`, requested by id or found by another reference.
  pub fn is_of(&self, id: ObjectId) -> bool {
    self.target == GameObjectReference::Id(id) || self.object.as_ref().is_some_and(|object| object.id == id)
  }
}
