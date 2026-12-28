use xrf_game_objects::ObjectId;

use crate::logic::wake::world_read::WorldRead;

/// Change of what the world's logic reads.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorldChange {
  pub read: WorldRead,
  /// Object it happened to: who came to hold an item or lost it, the volume, the creature, or the subject of a state
  /// machine. `None` for a fact and a state machine without one.
  pub object: Option<ObjectId>,
}

impl WorldChange {
  /// Creates a change of `read` that happened to no object.
  pub(crate) fn new(read: WorldRead) -> Self {
    Self { read, object: None }
  }

  /// Creates a change of `read` that happened to `object`.
  pub(crate) fn of_object(read: WorldRead, object: ObjectId) -> Self {
    Self {
      read,
      object: Some(object),
    }
  }
}
