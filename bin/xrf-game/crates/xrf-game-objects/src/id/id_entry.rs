use xrf_game_archive::Archived;

use crate::id::object_id::ObjectId;

/// Id table value with its id, so lookups by an older generation of the slot find nothing.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub(crate) struct IdEntry<T> {
  #[archived(required)]
  pub(crate) id: ObjectId,
  #[archived(required)]
  pub(crate) value: T,
}
