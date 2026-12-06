use xrf_game_objects::ObjectId;

use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// Inspect read result: the target asked and the object, `None` when the registry holds no object by that id or slot.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectReport {
  pub target: GameInspectTarget,
  pub object: Option<GameInspectObject>,
}

impl GameInspectReport {
  /// Returns whether this read is of `id`, asked by id or found in the slot asked.
  pub(crate) fn is_of(&self, id: ObjectId) -> bool {
    self.target == GameInspectTarget::Id(id) || self.object.as_ref().is_some_and(|object| object.id == id)
  }

  /// Returns why no object was found.
  pub(crate) fn describe_absent(&self) -> String {
    match self.target {
      GameInspectTarget::Id(id) => format!("No object {id}: the registry holds none by that id, or let it go"),
      GameInspectTarget::Slot(slot) => format!("Slot {slot} holds no object now"),
    }
  }
}
