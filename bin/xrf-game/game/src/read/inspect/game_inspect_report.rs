use xrf_game_objects::ObjectId;

use crate::read::inspect::game_inspect_object::GameInspectObject;
use crate::read::inspect::game_inspect_target::GameInspectTarget;

/// What the inspect read found: what it was asked to read, and the object, none where the registry holds no object by
/// that id, as one let go, or none in that slot.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameInspectReport {
  pub target: GameInspectTarget,
  pub object: Option<GameInspectObject>,
}

impl GameInspectReport {
  /// Whether it is a read of `id`: asked by it, or found standing in the slot asked.
  pub(crate) fn is_of(&self, id: ObjectId) -> bool {
    self.target == GameInspectTarget::Id(id) || self.object.as_ref().is_some_and(|object| object.id == id)
  }

  /// Why it found no object.
  pub(crate) fn describe_absent(&self) -> String {
    match self.target {
      GameInspectTarget::Id(id) => format!("No object {id}: the registry holds none by that id, or let it go"),
      GameInspectTarget::Slot(slot) => format!("Slot {slot} holds no object now"),
    }
  }
}
