use xrf_game_serialization::StateSerialize;

use crate::id::object_id::ObjectId;

/// Table value with its full id, so an older generation of the slot finds nothing.
#[derive(Clone, Debug, PartialEq, Eq, StateSerialize)]
pub(crate) struct IdEntry<T> {
  #[state(required)]
  pub(crate) id: ObjectId,
  #[state(required)]
  pub(crate) value: T,
}
