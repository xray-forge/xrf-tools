use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::id::id_entry::IdEntry;
use crate::id::object_id::ObjectId;

/// Dense table of values by object id. Lookups index directly, and iteration runs in id order, the same every run.
///
/// Stale ids find nothing. Only the registry adds and removes rows. The stamp ([`Self::get_stamp`]) tells an unchanged
/// table without comparing rows; saves, the digest and equality ignore it.
#[derive(Clone, Debug)]
pub struct IdMap<T> {
  slots: Vec<Option<IdEntry<T>>>,
  count: usize,
  /// Count of changes and lent `&mut`s.
  stamp: u64,
}

impl<T> Default for IdMap<T> {
  fn default() -> Self {
    Self {
      slots: Vec::new(),
      count: 0,
      stamp: 0,
    }
  }
}

impl<T: PartialEq> PartialEq for IdMap<T> {
  /// Compares rows with their ids, ignoring empty slots and the stamp.
  fn eq(&self, other: &Self) -> bool {
    self.count == other.count && self.slots.iter().flatten().eq(other.slots.iter().flatten())
  }
}

impl<T: Eq> Eq for IdMap<T> {}

impl<T: StateSerialize> StateSerialize for IdMap<T> {
  /// Writes the row count, then each row with its id in id order, without the stamp.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self { slots, count, stamp: _ } = self;

    writer.begin_sequence(*count);

    for entry in slots.iter().flatten() {
      entry.write(writer);
    }

    writer.end_sequence();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let count: usize = reader.begin_sequence()?;
    let mut map: Self = Self::default();
    let mut last: Option<usize> = None;

    for _ in 0..count {
      let Some(IdEntry { id, value }) = reader.read_item(IdEntry::<T>::read)? else {
        continue;
      };
      let slot: usize = id.get_slot();

      if last.is_some_and(|last| slot <= last) {
        return Err(XrfError::serialization(format!(
          "A save's id table holds {id} out of id order"
        )));
      }

      last = Some(slot);
      map.insert(id, value);
    }

    reader.end_sequence()?;

    Ok(map)
  }
}

impl<T> IdMap<T> {
  /// Inserts `value` at `id` and returns the previous value of the same id.
  ///
  /// A row of an earlier object in the slot is replaced, not returned.
  pub(crate) fn insert(&mut self, id: ObjectId, value: T) -> Option<T> {
    let index: usize = id.get_slot();

    self.bump();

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

    let value: Option<T> = slot.take().map(|entry| entry.value);

    self.count -= 1;
    self.bump();

    value
  }

  /// Returns the stamp, which advances on every change and every `&mut` lent; an equal stamp means an unchanged table.
  pub fn get_stamp(&self) -> u64 {
    self.stamp
  }

  pub fn get(&self, id: ObjectId) -> Option<&T> {
    self
      .slots
      .get(id.get_slot())?
      .as_ref()
      .filter(|entry| entry.id == id)
      .map(|entry| &entry.value)
  }

  /// Returns the value at `id` mutably; finding it advances the stamp, written or not.
  pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut T> {
    if !self.contains(id) {
      return None;
    }

    self.bump();

    self
      .slots
      .get_mut(id.get_slot())?
      .as_mut()
      .map(|entry| &mut entry.value)
  }

  pub fn contains(&self, id: ObjectId) -> bool {
    self.get(id).is_some()
  }

  /// Returns the id in slot `index`, regardless of its generation.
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

  /// Iterates values with ids in id order, starting at `id`'s slot.
  pub fn iter_from(&self, id: ObjectId) -> impl Iterator<Item = (ObjectId, &T)> {
    let start: usize = id.get_slot().min(self.slots.len());

    self.slots[start..]
      .iter()
      .filter_map(|slot| slot.as_ref().map(|entry| (entry.id, &entry.value)))
  }

  /// Iterates values mutably with ids in id order, advancing the stamp once.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.bump();

    self
      .slots
      .iter_mut()
      .filter_map(|slot| slot.as_mut().map(|entry| (entry.id, &mut entry.value)))
  }

  /// Advances the stamp.
  fn bump(&mut self) {
    self.stamp += 1;
  }
}
