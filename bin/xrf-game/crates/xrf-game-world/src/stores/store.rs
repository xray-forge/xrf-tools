use std::iter;
use std::marker::PhantomData;

use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::{Archived, StateReader, StateWriter};
use xrf_game_objects::{ObjectId, ObjectLifecycle};

use crate::stores::offline_policy::OfflinePolicy;
use crate::stores::row_mut::RowMut;
use crate::stores::store_row::StoreRow;

/// One kind of per-object data in the game world, a component store as EnTT and Bevy keep one: rows by object slot, so
/// lookups index directly and walks run in id order, the same every run, passing over blocks of slots without a row, so
/// a few rows among a large map's objects cost a walk little. Each row keeps its object's full id, so a stale id finds
/// nothing, and the tick it last changed on: inserting stamps it, and so does a mutable borrow of a lent row
/// (`RowMut`), or `update_if_changed` once the value it leaves differs. `L` is its [`OfflinePolicy`], `Online` or
/// `Persistent`: `forget` ends released objects' rows, and offline ones' too in a store of `Online` objects, and
/// `extract_forgotten` hands the ended rows back to an owner that must undo what they hold elsewhere. The policy is the
/// store's, not the row type's, so one row type serves stores of either.
#[derive(Clone, Debug)]
pub struct Store<T, L> {
  slots: Vec<Option<StoreRow<T>>>,
  /// How many rows each block of [`Self::BLOCK`] slots holds.
  blocks: Vec<usize>,
  count: usize,
  /// The store's offline policy, which holds no value and is never saved.
  policy: PhantomData<L>,
}

impl<T, L> Default for Store<T, L> {
  fn default() -> Self {
    Self {
      slots: Vec::new(),
      blocks: Vec::new(),
      count: 0,
      policy: PhantomData,
    }
  }
}

impl<T: PartialEq, L> PartialEq for Store<T, L> {
  /// Compares rows with their ids and change ticks, as the digest does: empty slots are room, not content.
  fn eq(&self, other: &Self) -> bool {
    self.count == other.count && self.iter_rows().eq(other.iter_rows())
  }
}

impl<T: Eq, L> Eq for Store<T, L> {}

impl<T: Archived, L> Archived for Store<T, L> {
  /// Writes the row count, then each row in id order with its change tick, as its digest does.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    // Slots and blocks are room, not content.
    let Self {
      slots: _,
      blocks: _,
      count,
      policy: _,
    } = self;

    writer.begin_sequence(*count);

    for row in self.iter_rows() {
      row.write(writer);
    }

    writer.end_sequence();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let count: usize = reader.begin_sequence()?;
    let mut store: Self = Self::default();
    let mut last: Option<usize> = None;

    for _ in 0..count {
      let Some(StoreRow {
        id,
        changed_tick,
        value,
      }) = reader.read_item(StoreRow::<T>::read)?
      else {
        continue;
      };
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

impl<T, L> Store<T, L> {
  /// Slots a walk passes over at once where none holds a row.
  const BLOCK: usize = 64;

  /// Inserts `value` at `id`, changed at `tick`, returning the previous value for the same id. A row of an earlier
  /// object in the slot is replaced, not returned.
  pub fn insert(&mut self, id: ObjectId, value: T, tick: u64) -> Option<T> {
    let index: usize = Self::get_slot(id);

    if self.slots.len() <= index {
      self.slots.resize_with(index + 1, || None);
      self.blocks.resize(self.slots.len().div_ceil(Self::BLOCK), 0);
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
        self.blocks[index / Self::BLOCK] += 1;
        self.count += 1;

        None
      }
    }
  }

  /// Removes and returns the value at `id`.
  pub fn remove(&mut self, id: ObjectId) -> Option<T> {
    let index: usize = Self::get_slot(id);
    let slot: &mut Option<StoreRow<T>> = self.slots.get_mut(index)?;

    if slot.as_ref().is_none_or(|row| row.id != id) {
      return None;
    }

    self.blocks[index / Self::BLOCK] -= 1;
    self.count -= 1;

    slot.take().map(|row| row.value)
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

  /// Lends `id`'s row for writing at `tick` as [`Self::get_mut`] does, first inserting a default one where it has none.
  pub fn get_mut_or_default(&mut self, id: ObjectId, tick: u64) -> RowMut<'_, T>
  where
    T: Default,
  {
    if !self.contains(id) {
      self.insert(id, T::default(), tick);
    }

    self.get_mut(id, tick).expect("a row was just inserted")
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
    self.iter_rows().map(|row| (row.id, &row.value))
  }

  /// Iterates the values changed on `tick` or later with ids in id order.
  pub fn iter_changed_since(&self, tick: u64) -> impl Iterator<Item = (ObjectId, &T)> {
    self
      .iter_rows()
      .filter(move |row| row.changed_tick >= tick)
      .map(|row| (row.id, &row.value))
  }

  /// Lends every row for writing at `tick` in id order; only those whose values are borrowed mutably change.
  pub fn iter_mut(&mut self, tick: u64) -> impl Iterator<Item = (ObjectId, RowMut<'_, T>)> {
    self
      .iter_rows_mut()
      .map(move |row| (row.id, RowMut::new(&mut row.value, &mut row.changed_tick, tick)))
  }

  /// Lends every row's value in id order with no row stamped changed, for a load making again the engine objects its
  /// rows hold by handle: that changes nothing a save or the digest holds, so the change ticks stay as saved. Any other
  /// write goes through [`Self::get_mut`] or [`Self::iter_mut`].
  pub fn iter_mut_unstamped(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.iter_rows_mut().map(|row| (row.id, &mut row.value))
  }

  /// Every row in id order.
  fn iter_rows(&self) -> impl Iterator<Item = &StoreRow<T>> {
    iter::zip(&self.blocks, self.slots.chunks(Self::BLOCK))
      .filter(|(rows, _)| **rows > 0)
      .flat_map(|(_, slots)| slots.iter().flatten())
  }

  /// As [`Self::iter_rows`], for writing.
  fn iter_rows_mut(&mut self) -> impl Iterator<Item = &mut StoreRow<T>> {
    iter::zip(&self.blocks, self.slots.chunks_mut(Self::BLOCK))
      .filter(|(rows, _)| **rows > 0)
      .flat_map(|(_, slots)| slots.iter_mut().flatten())
  }

  fn find(&self, id: ObjectId) -> Option<&StoreRow<T>> {
    self.slots.get(Self::get_slot(id))?.as_ref().filter(|row| row.id == id)
  }

  /// Returns `id`'s slot as a row position.
  fn get_slot(id: ObjectId) -> usize {
    usize::try_from(id.get_index()).unwrap_or(usize::MAX)
  }
}

impl<T: Clone + PartialEq, L> Store<T, L> {
  /// Runs `change` on `id`'s row at `tick`, stamping it changed only when its value then differs from before
  /// ([`RowMut::update_if_changed`]); `None`, with nothing run, for an id with no row.
  pub fn update_if_changed<R>(&mut self, id: ObjectId, tick: u64, change: impl FnOnce(&mut T) -> R) -> Option<R> {
    self.get_mut(id, tick).map(|mut row| row.update_if_changed(change))
  }
}

impl<T, L: OfflinePolicy> Store<T, L> {
  /// Removes the rows of every object `lifecycle` released, then, when the policy ends rows offline, of every object it
  /// took offline.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.extract_forgotten(lifecycle).for_each(drop);
  }

  /// Removes and yields, as it is walked, the rows `forget` ends with their ids: released objects' first, then, when
  /// the policy ends rows offline, those of objects taken offline, each in the lifecycle's order. Like `extract_if`, it
  /// removes only the rows it yields, so a walk stopped early leaves the rest in place.
  pub fn extract_forgotten<'a>(
    &'a mut self,
    lifecycle: &'a ObjectLifecycle,
  ) -> impl Iterator<Item = (ObjectId, T)> + 'a {
    let offline: &[ObjectId] = if L::ENDS_OFFLINE { lifecycle.get_offline() } else { &[] };

    lifecycle
      .get_released()
      .iter()
      .chain(offline)
      .filter_map(|id| self.remove(*id).map(|value| (*id, value)))
  }
}
