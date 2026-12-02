use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::id_entry::IdEntry;
use crate::id::object_id::ObjectId;

/// Dense table of values by object id: lookups index directly and iteration runs in id order, the same every run, which
/// deterministic steps rely on. Values keep their ids, so stale ids find nothing. Only the registry adds and removes
/// rows; others read or change values in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdMap<T> {
  slots: Vec<Option<IdEntry<T>>>,
  count: usize,
}

impl<T> Default for IdMap<T> {
  fn default() -> Self {
    Self {
      slots: Vec::new(),
      count: 0,
    }
  }
}

impl<T: StateDigest> StateDigest for IdMap<T> {
  /// Writes the row count, then each row with its id in id order, so tables with the same rows digest alike regardless
  /// of empty slots.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { slots, count } = self;

    count.digest(hasher);

    for entry in slots.iter().flatten() {
      entry.digest(hasher);
    }
  }
}

impl<T> IdMap<T> {
  /// Inserts `value` at `id`, returning the previous value for the same id. Rows of an earlier object in the slot are
  /// replaced, not returned.
  pub(crate) fn insert(&mut self, id: ObjectId, value: T) -> Option<T> {
    let index: usize = id.get_slot();

    if self.slots.len() <= index {
      self.slots.resize_with(index + 1, || None);
    }

    match self.slots[index].replace(IdEntry { id, value }) {
      Some(previous) if previous.id == id => Some(previous.value),
      Some(_) => None,
      None => {
        self.count += 1;

        None
      }
    }
  }

  /// Removes and returns the value at `id`.
  pub(crate) fn remove(&mut self, id: ObjectId) -> Option<T> {
    let slot: &mut Option<IdEntry<T>> = self.slots.get_mut(id.get_slot())?;

    if slot.as_ref().is_none_or(|entry| entry.id != id) {
      return None;
    }

    self.count -= 1;

    slot.take().map(|entry| entry.value)
  }

  pub fn get(&self, id: ObjectId) -> Option<&T> {
    self
      .slots
      .get(id.get_slot())?
      .as_ref()
      .filter(|entry| entry.id == id)
      .map(|entry| &entry.value)
  }

  pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut T> {
    self
      .slots
      .get_mut(id.get_slot())?
      .as_mut()
      .filter(|entry| entry.id == id)
      .map(|entry| &mut entry.value)
  }

  pub fn contains(&self, id: ObjectId) -> bool {
    self.get(id).is_some()
  }

  /// Returns the id in slot `index`, whatever its generation.
  pub(crate) fn find_in_slot(&self, index: u32) -> Option<ObjectId> {
    let slot: usize = usize::try_from(index).ok()?;

    self.slots.get(slot)?.as_ref().map(|entry| entry.id)
  }

  /// Returns the value count.
  pub fn len(&self) -> usize {
    self.count
  }

  pub fn is_empty(&self) -> bool {
    self.count == 0
  }

  /// Iterates values with ids in id order.
  pub fn iter(&self) -> impl Iterator<Item = (ObjectId, &T)> {
    self.iter_from(ObjectId::of_index(0))
  }

  /// Iterates values with ids in id order from `id`'s slot inclusive, where an interrupted walk resumes.
  pub fn iter_from(&self, id: ObjectId) -> impl Iterator<Item = (ObjectId, &T)> {
    let start: usize = id.get_slot().min(self.slots.len());

    self.slots[start..]
      .iter()
      .filter_map(|slot| slot.as_ref().map(|entry| (entry.id, &entry.value)))
  }

  /// Iterates values mutably with ids in id order.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self
      .slots
      .iter_mut()
      .filter_map(|slot| slot.as_mut().map(|entry| (entry.id, &mut entry.value)))
  }
}
