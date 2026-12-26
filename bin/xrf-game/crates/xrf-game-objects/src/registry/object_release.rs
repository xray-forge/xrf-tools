use crate::id::object_id::ObjectId;

/// Objects removed by one [`crate::ObjectRegistry::release`], in id order; empty for an unknown object.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectRelease {
  ids: Vec<ObjectId>,
}

impl ObjectRelease {
  /// Creates the release of `ids`, sorting them.
  pub(crate) fn new(mut ids: Vec<ObjectId>) -> Self {
    ids.sort_unstable();

    Self { ids }
  }

  /// Returns the released ids in id order.
  pub fn get_ids(&self) -> &[ObjectId] {
    &self.ids
  }

  /// Returns whether `id` was released.
  pub fn contains(&self, id: ObjectId) -> bool {
    self.ids.binary_search(&id).is_ok()
  }

  /// Returns whether no object was released.
  pub fn is_empty(&self) -> bool {
    self.ids.is_empty()
  }
}
