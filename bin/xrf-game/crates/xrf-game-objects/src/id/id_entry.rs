use xrf_game_archive::Archived;

use crate::id::object_id::ObjectId;

/// Table value with its full id, so an older generation of the slot finds nothing.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub(crate) struct IdEntry<T> {
  #[archived(required)]
  pub(crate) id: ObjectId,
  #[archived(required)]
  pub(crate) value: T,
}
