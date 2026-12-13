use xrf_error::{XrfError, XrfResult};

use crate::archive::archived::Archived;
use crate::archive::state_reader::StateReader;
use crate::archive::state_writer::StateWriter;
use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::id_entry::IdEntry;
use crate::id::object_id::ObjectId;
use crate::registry::object_lifecycle::ObjectLifecycle;

/// Sparse table by object id for data only some objects have, such as online state or a system's per-object data. Rows
/// are kept in id order, so walks cost the row count and repeat every run; lookups binary-search and inserts or
/// removals shift later rows. Rows keep full ids, so stale ids find nothing, and tables outside the registry drop
/// released rows with `forget` from the registry's lifecycle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectTable<T> {
  rows: Vec<IdEntry<T>>,
}

impl<T> Default for ObjectTable<T> {
  fn default() -> Self {
    Self { rows: Vec::new() }
  }
}

impl<T: StateDigest> StateDigest for ObjectTable<T> {
  /// Writes the row count, then each row with its id in id order.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { rows } = self;

    rows.digest(hasher);
  }
}

impl<T: Archived> Archived for ObjectTable<T> {
  /// Writes the row count, then each row with its id in id order, as its digest does.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    let Self { rows } = self;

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

    Ok(Self { rows })
  }
}

impl<T> ObjectTable<T> {
  /// Inserts `value` at `id`, returning the previous value for the same id.
  pub fn insert(&mut self, id: ObjectId, value: T) -> Option<T> {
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

    Some(self.rows.remove(index).value)
  }

  /// Removes the rows of every object `lifecycle` released, in one walk.
  pub fn forget(&mut self, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_released().is_empty() {
      return;
    }

    self.rows.retain(|row| !lifecycle.is_released(row.id));
  }

  /// Removes the rows of every object `lifecycle` took offline, in one walk, for tables of online objects alone.
  pub fn forget_offline(&mut self, lifecycle: &ObjectLifecycle) {
    if lifecycle.get_offline().is_empty() {
      return;
    }

    self.rows.retain(|row| !lifecycle.is_offline(row.id));
  }

  /// Keeps only the rows `keep` answers `true` for, in one walk.
  pub fn retain(&mut self, mut keep: impl FnMut(ObjectId, &T) -> bool) {
    self.rows.retain(|row| keep(row.id, &row.value));
  }

  pub fn get(&self, id: ObjectId) -> Option<&T> {
    let index: usize = self.find(id).ok()?;

    Some(&self.rows[index].value)
  }

  pub fn get_mut(&mut self, id: ObjectId) -> Option<&mut T> {
    let index: usize = self.find(id).ok()?;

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

  /// Iterates values mutably with ids in id order.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.rows.iter_mut().map(|row| (row.id, &mut row.value))
  }

  /// Finds `id`'s row, or where to insert it in id order.
  fn find(&self, id: ObjectId) -> Result<usize, usize> {
    self.rows.binary_search_by(|row| row.id.cmp(&id))
  }
}
