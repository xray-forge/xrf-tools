use crate::Archived;
use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::object_id::ObjectId;

/// Id table value with its id, so lookups by an older generation of the slot find nothing.
#[derive(Clone, Debug, PartialEq, Eq, Archived)]
pub(crate) struct IdEntry<T> {
  #[archived(required)]
  pub(crate) id: ObjectId,
  #[archived(required)]
  pub(crate) value: T,
}

impl<T: StateDigest> StateDigest for IdEntry<T> {
  /// Writes the id, then the value.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { id, value } = self;

    id.digest(hasher);
    value.digest(hasher);
  }
}
