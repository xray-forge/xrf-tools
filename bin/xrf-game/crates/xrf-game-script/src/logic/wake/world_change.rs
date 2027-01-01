use xrf_game_objects::ObjectId;

use crate::logic::wake::world_read::WorldRead;

/// Change of what the world's logic reads.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct WorldChange {
  pub read: WorldRead,
  /// Object it concerns, the one of which a condition asks: who came to hold an item or lost it, who entered or exited
  /// a volume, who died or came to life, or the subject of a state machine. `None` for a fact and a state machine
  /// without one.
  pub object: Option<ObjectId>,
}

impl WorldChange {
  /// Creates a change of `read` that concerns no object.
  pub(crate) fn new(read: WorldRead) -> Self {
    Self { read, object: None }
  }

  /// Creates a change of `read` that concerns `object`.
  pub(crate) fn of_object(read: WorldRead, object: ObjectId) -> Self {
    Self {
      read,
      object: Some(object),
    }
  }
}
