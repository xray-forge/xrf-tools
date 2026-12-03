use crate::id::object_id::ObjectId;

/// Objects the registry created, released, brought online or took offline since its lifecycle was last taken, each list
/// in id order. One object may be in several lists, as one brought online and released in one step is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectLifecycle {
  created: Vec<ObjectId>,
  released: Vec<ObjectId>,
  online: Vec<ObjectId>,
  offline: Vec<ObjectId>,
}

impl ObjectLifecycle {
  /// Returns the objects created during play.
  pub fn get_created(&self) -> &[ObjectId] {
    &self.created
  }

  /// Returns the released objects, with everything their releases let go.
  pub fn get_released(&self) -> &[ObjectId] {
    &self.released
  }

  /// Returns the objects brought online.
  pub fn get_online(&self) -> &[ObjectId] {
    &self.online
  }

  /// Returns the objects taken offline.
  pub fn get_offline(&self) -> &[ObjectId] {
    &self.offline
  }

  /// Returns whether `id` was released.
  pub fn is_released(&self, id: ObjectId) -> bool {
    self.released.binary_search(&id).is_ok()
  }

  /// Returns whether `id` was taken offline.
  pub fn is_offline(&self, id: ObjectId) -> bool {
    self.offline.binary_search(&id).is_ok()
  }

  /// Returns whether nothing happened to any object.
  pub fn is_empty(&self) -> bool {
    self.created.is_empty() && self.released.is_empty() && self.online.is_empty() && self.offline.is_empty()
  }

  pub(crate) fn add_created(&mut self, id: ObjectId) {
    Self::add(&mut self.created, id);
  }

  pub(crate) fn add_released(&mut self, id: ObjectId) {
    Self::add(&mut self.released, id);
  }

  pub(crate) fn add_online(&mut self, id: ObjectId) {
    Self::add(&mut self.online, id);
  }

  pub(crate) fn add_offline(&mut self, id: ObjectId) {
    Self::add(&mut self.offline, id);
  }

  /// Adds `id` to `ids` in id order, once.
  fn add(ids: &mut Vec<ObjectId>, id: ObjectId) {
    if let Err(index) = ids.binary_search(&id) {
      ids.insert(index, id);
    }
  }
}
