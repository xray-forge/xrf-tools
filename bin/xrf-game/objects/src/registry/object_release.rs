use crate::id::object_id::ObjectId;

/// Objects one release let go (`ObjectRegistry::release`), in id order; empty for an unknown object. The registry
/// already removed its own rows; the game state passes this to tables kept elsewhere (`ObjectTable::forget`).
#[must_use = "every table kept by object id outside the registry forgets what a release let go"]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectRelease {
  ids: Vec<ObjectId>,
}

impl ObjectRelease {
  /// Creates the release of `ids`, sorted.
  pub(crate) fn new(mut ids: Vec<ObjectId>) -> Self {
    ids.sort_unstable();

    Self { ids }
  }

  /// Returns the released ids in order.
  pub fn get_ids(&self) -> &[ObjectId] {
    &self.ids
  }

  /// Returns whether `id` was released.
  pub fn contains(&self, id: ObjectId) -> bool {
    self.ids.binary_search(&id).is_ok()
  }

  /// Returns whether nothing was released.
  pub fn is_empty(&self) -> bool {
    self.ids.is_empty()
  }
}
