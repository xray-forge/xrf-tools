use std::iter;
use std::marker::PhantomData;

use xrf_error::{XrfError, XrfResult};
use xrf_game_objects::{ObjectId, ObjectLifecycle};
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::stores::offline_policy::OfflinePolicy;
use crate::stores::row_mut::RowMut;
use crate::stores::store_row::StoreRow;

/// One kind of per-object data in the game world, with a row for each object that has it.
///
/// Rows are indexed by object slot, so lookups are direct and walks run in id order, the same every run. A walk skips
/// blocks of slots without rows. Each row has its object's full id, so a stale id finds nothing, and the tick of its
/// last change. An insert sets that tick, as does a mutable borrow of a row's value ([`RowMut`]).
///
/// `L` is the [`OfflinePolicy`], `Online` or `Persistent`. It belongs to the store, so one row type can be in stores of
/// either. [`Self::forget`] ends the rows of released objects, and of offline ones in an `Online` store.
#[derive(Clone, Debug)]
pub struct Store<T, L> {
  slots: Vec<Option<StoreRow<T>>>,
  /// Number of rows in each block of [`Self::BLOCK`] slots.
  blocks: Vec<usize>,
  count: usize,
  /// Offline policy, which has no value and is never saved.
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
  /// Compares the rows with their ids and change ticks, as the digest does, and ignores empty slots.
  fn eq(&self, other: &Self) -> bool {
    self.count == other.count && self.iter_rows().eq(other.iter_rows())
  }
}

impl<T: Eq, L> Eq for Store<T, L> {}

impl<T: StateSerialize, L> StateSerialize for Store<T, L> {
  /// Writes the number of rows, then each row in id order with its change tick.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    // Slots and blocks are capacity, not content.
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
  /// Number of slots a walk skips at once when they have no row.
  const BLOCK: usize = 64;

  /// Inserts `value` for `id`, changed at `tick`, and returns the earlier value of the same id. A row of an earlier
  /// object in the slot is replaced and not returned.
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

  /// Removes the row of `id` and returns its value.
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

  /// Returns the row of `id` for writing at `tick`. A mutable borrow of its value marks it changed.
  pub fn get_mut(&mut self, id: ObjectId, tick: u64) -> Option<RowMut<'_, T>> {
    let row: &mut StoreRow<T> = self
      .slots
      .get_mut(Self::get_slot(id))?
      .as_mut()
      .filter(|row| row.id == id)?;

    Some(RowMut::new(&mut row.value, &mut row.changed_tick, tick))
  }

  /// Returns the row of `id` as [`Self::get_mut`] does, first inserting a default one when there is none.
  pub fn get_mut_or_default(&mut self, id: ObjectId, tick: u64) -> RowMut<'_, T>
  where
    T: Default,
  {
    if !self.contains(id) {
      self.insert(id, T::default(), tick);
    }

    self.get_mut(id, tick).expect("a row was just inserted")
  }

  /// Returns the tick of the last change to the row of `id`.
  pub fn get_changed_tick(&self, id: ObjectId) -> Option<u64> {
    self.find(id).map(|row| row.changed_tick)
  }

  pub fn contains(&self, id: ObjectId) -> bool {
    self.find(id).is_some()
  }

  /// Returns the number of rows.
  pub fn len(&self) -> usize {
    self.count
  }

  pub fn is_empty(&self) -> bool {
    self.count == 0
  }

  /// Iterates over the values with their ids, in id order.
  pub fn iter(&self) -> impl Iterator<Item = (ObjectId, &T)> {
    self.iter_rows().map(|row| (row.id, &row.value))
  }

  /// Iterates over the values changed at `tick` or later with their ids, in id order.
  pub fn iter_changed_since(&self, tick: u64) -> impl Iterator<Item = (ObjectId, &T)> {
    self
      .iter_rows()
      .filter(move |row| row.changed_tick >= tick)
      .map(|row| (row.id, &row.value))
  }

  /// Iterates over the rows for writing at `tick`, in id order. Only those whose values are borrowed mutably change.
  pub fn iter_mut(&mut self, tick: u64) -> impl Iterator<Item = (ObjectId, RowMut<'_, T>)> {
    self
      .iter_rows_mut()
      .map(move |row| (row.id, RowMut::new(&mut row.value, &mut row.changed_tick, tick)))
  }

  /// Iterates over the values for writing in id order, without marking any row changed.
  ///
  /// It is only for a load that creates again the engine objects its rows hold by handle, which changes nothing a save
  /// or the digest holds. Any other write uses [`Self::get_mut`] or [`Self::iter_mut`].
  pub fn iter_mut_unstamped(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.iter_rows_mut().map(|row| (row.id, &mut row.value))
  }

  /// Iterates over the rows in id order.
  fn iter_rows(&self) -> impl Iterator<Item = &StoreRow<T>> {
    iter::zip(&self.blocks, self.slots.chunks(Self::BLOCK))
      .filter(|(rows, _)| **rows > 0)
      .flat_map(|(_, slots)| slots.iter().flatten())
  }

  /// Iterates over the rows for writing, in id order.
  fn iter_rows_mut(&mut self) -> impl Iterator<Item = &mut StoreRow<T>> {
    iter::zip(&self.blocks, self.slots.chunks_mut(Self::BLOCK))
      .filter(|(rows, _)| **rows > 0)
      .flat_map(|(_, slots)| slots.iter_mut().flatten())
  }

  fn find(&self, id: ObjectId) -> Option<&StoreRow<T>> {
    self.slots.get(Self::get_slot(id))?.as_ref().filter(|row| row.id == id)
  }

  /// Returns the position of the slot of `id`.
  fn get_slot(id: ObjectId) -> usize {
    usize::try_from(id.get_index()).unwrap_or(usize::MAX)
  }
}

impl<T: Clone + PartialEq, L> Store<T, L> {
  /// Runs `change` on the row of `id`, marking it changed at `tick` only when its value then differs
  /// ([`RowMut::update_if_changed`]). Returns `None` without running it when there is no row.
  pub fn update_if_changed<R>(&mut self, id: ObjectId, tick: u64, change: impl FnOnce(&mut T) -> R) -> Option<R> {
    self.get_mut(id, tick).map(|mut row| row.update_if_changed(change))
  }
}

impl<T, L: OfflinePolicy> Store<T, L> {
  /// Removes the rows of every object that `lifecycle` released and, in an `Online` store, of every object it took
  /// offline.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    self.extract_forgotten(lifecycle).for_each(drop);
  }

  /// Removes the rows that [`Self::forget`] would and yields them with their ids, for an owner that must undo what they
  /// hold elsewhere.
  ///
  /// Released objects come first, then those taken offline, each in the lifecycle's order. Like `extract_if`, it
  /// removes only the rows it yields, so a walk stopped early leaves the rest.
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
