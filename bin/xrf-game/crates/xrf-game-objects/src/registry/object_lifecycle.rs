use crate::id::object_id::ObjectId;
use crate::registry::object_transfer::ObjectTransfer;

/// Objects the registry created, released, brought online or took offline since the last take, and creatures that died
/// or came to life, each list in id order; and the objects that changed holder, in the order they did.
///
/// An object may be in several lists.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectLifecycle {
  created: Vec<ObjectId>,
  released: Vec<ObjectId>,
  online: Vec<ObjectId>,
  offline: Vec<ObjectId>,
  life_changes: Vec<ObjectId>,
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

  /// Returns the creatures that died or came to life, and those released alive.
  pub fn get_life_changes(&self) -> &[ObjectId] {
    &self.life_changes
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
      && self.life_changes.is_empty()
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

  pub(crate) fn add_life_change(&mut self, id: ObjectId) {
    Self::add(&mut self.life_changes, id);
  }

  pub(crate) fn add_transfer(&mut self, transfer: ObjectTransfer) {
    self.transfers.push(transfer);
  }

  pub(crate) fn forget_creation(&mut self) {
    self.created.clear();
    self.life_changes.clear();
    self.transfers.clear();
  }

  /// Adds `id` to `ids` in id order, unless present.
  fn add(ids: &mut Vec<ObjectId>, id: ObjectId) {
    if let Err(index) = ids.binary_search(&id) {
      ids.insert(index, id);
    }
  }
}
