use xrf_game_objects::{ObjectId, StateDigest, StateHasher};

/// A store's value with its object's id and the tick it last changed on, so lookups by an older generation of the
/// slot find nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StoreRow<T> {
  pub(crate) id: ObjectId,
  pub(crate) changed_tick: u64,
  pub(crate) value: T,
}

impl<T: StateDigest> StateDigest for StoreRow<T> {
  /// Writes the id, the change tick, then the value.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      id,
      changed_tick,
      value,
    } = self;

    id.digest(hasher);
    changed_tick.digest(hasher);
    value.digest(hasher);
  }
}
