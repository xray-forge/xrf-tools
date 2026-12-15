use xrf_error::{XrfError, XrfResult};
use xrf_game_archive::{Archived, StateReader, StateWriter};

use crate::id::id_entry::IdEntry;
use crate::id::object_id::ObjectId;
use crate::registry::object_lifecycle::ObjectLifecycle;

/// Sparse table by object id for data only some objects have, such as online state or a system's per-object data. Rows
/// are kept in id order, so walks cost the row count and repeat every run; lookups binary-search and inserts or
/// removals shift later rows. Rows keep full ids, so stale ids find nothing, and tables outside the registry drop
/// released rows with `forget` from the registry's lifecycle.
///
/// Its stamp (`get_stamp`) moves on every change and every `&mut` it lends, so a reader can tell an unchanged table
/// without comparing rows. The stamp is no state: saves, the digest and equality leave it out.
#[derive(Clone, Debug)]
pub struct ObjectTable<T> {
  rows: Vec<IdEntry<T>>,
  /// Changes and lent `&mut`s so far, bumped by the mutating methods alone.
  stamp: u64,
}

impl<T> Default for ObjectTable<T> {
  fn default() -> Self {
    Self {
      rows: Vec::new(),
      stamp: 0,
    }
  }
}

impl<T: PartialEq> PartialEq for ObjectTable<T> {
  /// Compares rows with their ids, the stamp left out: two tables of the same rows are equal however they came by them.
  fn eq(&self, other: &Self) -> bool {
    self.rows == other.rows
  }
}

impl<T: Eq> Eq for ObjectTable<T> {}

impl<T: Archived> Archived for ObjectTable<T> {
  /// Writes the row count, then each row with its id in id order, as its digest does; the stamp is no state.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self { rows, stamp: _ } = self;

    rows.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let rows: Vec<IdEntry<T>> = Vec::read(reader)?;

    if let Some(pair) = rows.windows(2).find(|pair| pair[0].id >= pair[1].id) {
      return Err(XrfError::serialization(format!(
        "A save's object table holds {} out of id order",
        pair[1].id
      )));
    }

    Ok(Self { rows, stamp: 0 })
  }
}

impl<T> ObjectTable<T> {
  /// Inserts `value` at `id`, returning the previous value for the same id.
  pub fn insert(&mut self, id: ObjectId, value: T) -> Option<T> {
    self.bump();

    match self.find(id) {
      Ok(index) => Some(std::mem::replace(&mut self.rows[index].value, value)),
      Err(index) => {
        self.rows.insert(index, IdEntry { id, value });

        None
      }
    }
  }

  /// Removes and returns the value at `id`.
  pub fn remove(&mut self, id: ObjectId) -> Option<T> {
    let index: usize = self.find(id).ok()?;

    self.bump();

    Some(self.rows.remove(index).value)
  }

  /// Removes the rows of every object `lifecycle` released, in one walk.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_released().is_empty() {
      return;
    }

    self.retain_rows(|row| !lifecycle.is_released(row.id));
  }

  /// Removes the rows of every object `lifecycle` took offline, in one walk, for tables of online objects alone.
  pub fn forget_offline(&mut self, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_offline().is_empty() {
      return;
    }

    self.retain_rows(|row| !lifecycle.is_offline(row.id));
  }

  /// Keeps only the rows `keep` answers `true` for, in one walk.
  pub fn retain(&mut self, mut keep: impl FnMut(ObjectId, &T) -> bool) {
    self.retain_rows(|row| keep(row.id, &row.value));
  }

  /// Returns the stamp, which moves on every change and every `&mut` lent: an equal stamp is an unchanged table.
  pub fn get_stamp(&self) -> u64 {
    self.stamp
  }

  pub fn get(&self, id: ObjectId) -> Option<&T> {
    let index: usize = self.find(id).ok()?;

    Some(&self.rows[index].value)
  }

  /// Lends the value at `id`, moving the stamp when it does, whether or not the value is then written.
  pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut T> {
    let index: usize = self.find(id).ok()?;

    self.bump();

    Some(&mut self.rows[index].value)
  }

  pub fn contains(&self, id: ObjectId) -> bool {
    self.find(id).is_ok()
  }

  /// Returns the value count.
  pub fn len(&self) -> usize {
    self.rows.len()
  }

  pub fn is_empty(&self) -> bool {
    self.rows.is_empty()
  }

  /// Iterates values with ids in id order.
  pub fn iter(&self) -> impl Iterator<Item = (ObjectId, &T)> {
    self.rows.iter().map(|row| (row.id, &row.value))
  }

  /// Iterates values mutably with ids in id order, moving the stamp once for the walk lent.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.bump();

    self.rows.iter_mut().map(|row| (row.id, &mut row.value))
  }

  /// Keeps the rows `keep` answers `true` for, moving the stamp when any went.
  fn retain_rows(&mut self, keep: impl FnMut(&IdEntry<T>) -> bool) {
    let before: usize = self.rows.len();

    self.rows.retain(keep);

    if self.rows.len() != before {
      self.bump();
    }
  }

  /// Moves the stamp on; the mutating methods alone call it.
  fn bump(&mut self) {
    self.stamp += 1;
  }

  /// Finds `id`'s row, or where to insert it in id order.
  fn find(&self, id: ObjectId) -> Result<usize, usize> {
    self.rows.binary_search_by(|row| row.id.cmp(&id))
  }
}
