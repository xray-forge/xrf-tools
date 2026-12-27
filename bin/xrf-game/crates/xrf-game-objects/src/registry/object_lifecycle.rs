use crate::id::object_id::ObjectId;
use crate::registry::object_transfer::ObjectTransfer;

/// Objects the registry created, released, brought online or took offline since the last take, each list in id order,
/// and those that changed holder, in the order they did.
///
/// An object may be in several lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectLifecycle {
  created: Vec<ObjectId>,
  released: Vec<ObjectId>,
  online: Vec<ObjectId>,
  offline: Vec<ObjectId>,
  transfers: Vec<ObjectTransfer>,
}

impl ObjectLifecycle {
  /// Returns the objects created during play.
  pub fn get_created(&self) -> &[ObjectId] {
    &self.created
  }

  /// Returns the released objects, held ones included.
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

  /// Returns the changes of holders.
  pub fn get_transfers(&self) -> &[ObjectTransfer] {
    &self.transfers
  }

  /// Returns whether `id` was released.
  pub fn is_released(&self, id: ObjectId) -> bool {
    self.released.binary_search(&id).is_ok()
  }

  /// Returns whether every list is empty.
  pub fn is_empty(&self) -> bool {
    self.created.is_empty()
      && self.released.is_empty()
      && self.online.is_empty()
      && self.offline.is_empty()
      && self.transfers.is_empty()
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

  pub(crate) fn add_transfer(&mut self, transfer: ObjectTransfer) {
    self.transfers.push(transfer);
  }

  pub(crate) fn forget_transfers(&mut self) {
    self.transfers.clear();
  }

  /// Adds `id` to `ids` in id order, unless present.
  fn add(ids: &mut Vec<ObjectId>, id: ObjectId) {
    if let Err(index) = ids.binary_search(&id) {
      ids.insert(index, id);
    }
  }
}
