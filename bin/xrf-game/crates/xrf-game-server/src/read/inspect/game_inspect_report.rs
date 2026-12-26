use xrf_game_objects::ObjectId;

use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// Result of an inspect read; the object is `None` when no object has the id or slot.
#[derive(Clone, Debug, PartialEq)]
pub struct GameInspectReport {
  pub target: GameInspectTarget,
  pub object: Option<GameInspectObject>,
}

impl GameInspectReport {
  /// Returns whether the read is of object `id`, requested by id or found in the slot.
  pub fn is_of(&self, id: ObjectId) -> bool {
    self.target == GameInspectTarget::Id(id) || self.object.as_ref().is_some_and(|object| object.id == id)
  }

  /// Returns the reason no object was found.
  pub fn describe_absent(&self) -> String {
    match self.target {
      GameInspectTarget::Id(id) => format!("No object {id}: the registry holds none by that id, or let it go"),
      GameInspectTarget::Slot(slot) => format!("Slot {slot} holds no object now"),
    }
  }
}
