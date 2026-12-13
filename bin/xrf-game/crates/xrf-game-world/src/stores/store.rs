use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::{Archived, ObjectId, ObjectLifecycle, StateDigest, StateHasher, StateReader, StateWriter};

use crate::stores::row_mut::RowMut;
use crate::stores::store_row::StoreRow;

/// One kind of per-object data in the game world, a component store as EnTT and Bevy keep one: rows dense by object
/// slot, so lookups index directly and walks run in id order, the same every run. Each row keeps its object's full id,
/// so a stale id finds nothing, and the tick it last changed on: inserting stamps it, and so does a mutable borrow of
/// a lent row (`RowMut`). Released objects' rows go with `forget`, offline ones' with `forget_offline` for stores of
/// online objects alone.
#[derive(Clone, Debug)]
pub struct Store<T> {
  slots: Vec<Option<StoreRow<T>>>,
  count: usize,
}

impl<T> Default for Store<T> {
  fn default() -> Self {
    Self {
      slots: Vec::new(),
      count: 0,
    }
  }
}

impl<T: StateDigest> StateDigest for Store<T> {
  /// Writes the row count, then each row in id order with its change tick, so stores with the same rows digest alike
  /// whatever their empty slots.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { slots, count } = self;

    count.digest(hasher);

    for StoreRow {
      id,
      changed_tick,
      value,
    } in slots.iter().flatten()
    {
      id.digest(hasher);
      changed_tick.digest(hasher);
      value.digest(hasher);
    }
  }
}

impl<T: PartialEq> PartialEq for Store<T> {
  /// Compares rows with their ids and change ticks, as the digest does: empty slots are room, not content.
  fn eq(&self, other: &Self) -> bool {
    self.count == other.count && self.slots.iter().flatten().eq(other.slots.iter().flatten())
  }
}

impl<T: Eq> Eq for Store<T> {}

impl<T: Archived> Archived for Store<T> {
  /// Writes the row count, then each row in id order with its change tick, as its digest does.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self { slots, count } = self;

    writer.begin_sequence(*count);

    for row in slots.iter().flatten() {
      row.write(writer);
    }

    writer.end_sequence();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let count: usize = reader.begin_sequence()?;
    let mut store: Self = Self::default();
    let mut last: Option<usize> = None;

    for _ in 0..count {
      let StoreRow {
        id,
        changed_tick,
        value,
      } = StoreRow::<T>::read(reader)?;
      let slot: usize = Self::get_slot(id);

      if last.is_some_and(|last| slot <= last) {
        return Err(XrfError::serialization(format!(
          "A save's store holds {id} out of id order"
        )));
      }

      last = Some(slot);
      store.insert(id, value, changed_tick);
    }

    reader.end_sequence()?;

    Ok(store)
  }
}

impl<T> Store<T> {
  /// Inserts `value` at `id`, changed at `tick`, returning the previous value for the same id. A row of an earlier
  /// object in the slot is replaced, not returned.
  pub fn insert(&mut self, id: ObjectId, value: T, tick: u64) -> Option<T> {
    let index: usize = Self::get_slot(id);

    if self.slots.len() <= index {
      self.slots.resize_with(index + 1, || None);
    }

    let row: StoreRow<T> = StoreRow {
      id,
      changed_tick: tick,
      value,
    };

    match self.slots[index].replace(row) {
      Some(previous) if previous.id == id => Some(previous.value),
      Some(_) => None,
      None => {
        self.count += 1;

        None
      }
    }
  }

  /// Removes and returns the value at `id`.
  pub fn remove(&mut self, id: ObjectId) -> Option<T> {
    let slot: &mut Option<StoreRow<T>> = self.slots.get_mut(Self::get_slot(id))?;

    if slot.as_ref().is_none_or(|row| row.id != id) {
      return None;
    }

    self.count -= 1;

    slot.take().map(|row| row.value)
  }

  /// Removes the rows of every object `lifecycle` released.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    for id in lifecycle.get_released() {
      self.remove(*id);
    }
  }

  /// Removes the rows of every object `lifecycle` took offline, for stores of online objects alone.
  pub fn forget_offline(&mut self, lifecycle: &ObjectLifecycle) {
    for id in lifecycle.get_offline() {
      self.remove(*id);
    }
  }

  pub fn get(&self, id: ObjectId) -> Option<&T> {
    self.find(id).map(|row| &row.value)
  }

  /// Lends `id`'s row for writing at `tick`, which a mutable borrow of its value stamps it changed on.
  pub fn get_mut(&mut self, id: ObjectId, tick: u64) -> Option<RowMut<'_, T>> {
    let row: &mut StoreRow<T> = self
      .slots
      .get_mut(Self::get_slot(id))?
      .as_mut()
      .filter(|row| row.id == id)?;

    Some(RowMut::new(&mut row.value, &mut row.changed_tick, tick))
  }

  /// Returns the tick `id`'s row last changed on.
  pub fn get_changed_tick(&self, id: ObjectId) -> Option<u64> {
    self.find(id).map(|row| row.changed_tick)
  }

  pub fn contains(&self, id: ObjectId) -> bool {
    self.find(id).is_some()
  }

  /// Returns the row count.
  pub fn len(&self) -> usize {
    self.count
  }

  pub fn is_empty(&self) -> bool {
    self.count == 0
  }

  /// Iterates values with ids in id order.
  pub fn iter(&self) -> impl Iterator<Item = (ObjectId, &T)> {
    self.slots.iter().flatten().map(|row| (row.id, &row.value))
  }

  /// Iterates the values changed on `tick` or later with ids in id order.
  pub fn iter_changed_since(&self, tick: u64) -> impl Iterator<Item = (ObjectId, &T)> {
    self
      .slots
      .iter()
      .flatten()
      .filter(move |row| row.changed_tick >= tick)
      .map(|row| (row.id, &row.value))
  }

  /// Lends every row for writing at `tick` in id order; only those whose values are borrowed mutably change.
  pub fn iter_mut(&mut self, tick: u64) -> impl Iterator<Item = (ObjectId, RowMut<'_, T>)> {
    self
      .slots
      .iter_mut()
      .flatten()
      .map(move |row| (row.id, RowMut::new(&mut row.value, &mut row.changed_tick, tick)))
  }

  fn find(&self, id: ObjectId) -> Option<&StoreRow<T>> {
    self.slots.get(Self::get_slot(id))?.as_ref().filter(|row| row.id == id)
  }

  /// Returns `id`'s slot as a row position.
  fn get_slot(id: ObjectId) -> usize {
    usize::try_from(id.get_index()).unwrap_or(usize::MAX)
  }
}
