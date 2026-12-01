use crate::id::object_id::ObjectId;

/// The objects one release let go (`ObjectRegistry::release`): the object asked and everything it held, in id order,
/// none where the object did not exist. The registry has taken every row of its own tables; the state composing the
/// game hands this to each table it keeps by id elsewhere (`ObjectTable::forget`), so no row outlives its object.
#[must_use = "every table kept by object id outside the registry forgets what a release let go"]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectRelease {
  ids: Vec<ObjectId>,
}

impl ObjectRelease {
  /// The release of `ids`, put in id order.
  pub(crate) fn new(mut ids: Vec<ObjectId>) -> Self {
    ids.sort_unstable();

    Self { ids }
  }

  /// The objects let go, in id order.
  pub fn get_ids(&self) -> &[ObjectId] {
    &self.ids
  }

  /// Whether it let `id` go.
  pub fn contains(&self, id: ObjectId) -> bool {
    self.ids.binary_search(&id).is_ok()
  }

  /// Whether it let nothing go, as for an object that did not exist.
  pub fn is_empty(&self) -> bool {
    self.ids.is_empty()
  }
}
