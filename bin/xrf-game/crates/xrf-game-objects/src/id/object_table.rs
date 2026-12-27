use xrf_error::{XrfError, XrfResult};
use xrf_game_serialization::{StateReader, StateSerialize, StateWriter};

use crate::id::id_entry::IdEntry;
use crate::id::object_id::ObjectId;

/// Sparse table by object id, for data only some objects have. Rows are sorted by id, so a walk costs the row count.
///
/// Lookups binary-search; inserts and removals shift later rows. Stale ids find nothing. The stamp
/// ([`Self::get_stamp`]) tells an unchanged table without comparing rows; saves, the digest and equality ignore it.
#[derive(Clone, Debug)]
pub struct ObjectTable<T> {
  rows: Vec<IdEntry<T>>,
  /// Count of changes and lent `&mut`s.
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
  /// Compares rows with their ids, ignoring the stamp.
  fn eq(&self, other: &Self) -> bool {
    self.rows == other.rows
  }
}

impl<T: Eq> Eq for ObjectTable<T> {}

impl<T: StateSerialize> StateSerialize for ObjectTable<T> {
  /// Writes the row count, then each row with its id in id order, without the stamp.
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

  /// Keeps only the rows for which `keep` returns `true`, advancing the stamp if any was removed.
  pub fn retain(&mut self, mut keep: impl FnMut(ObjectId, &T) -> bool) {
    let before: usize = self.rows.len();

    self.rows.retain(|row| keep(row.id, &row.value));

    if self.rows.len() != before {
      self.bump();
    }
  }

  /// Returns the stamp, which advances on every change and every `&mut` lent; an equal stamp means an unchanged table.
  pub fn get_stamp(&self) -> u64 {
    self.stamp
  }

  pub fn get(&self, id: ObjectId) -> Option<&T> {
    let index: usize = self.find(id).ok()?;

    Some(&self.rows[index].value)
  }

  /// Returns the value at `id` mutably; finding it advances the stamp, written or not.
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

  /// Iterates values mutably with ids in id order, advancing the stamp once.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.bump();

    self.rows.iter_mut().map(|row| (row.id, &mut row.value))
  }

  /// Advances the stamp.
  fn bump(&mut self) {
    self.stamp += 1;
  }

  /// Returns the index of `id`'s row, or the index to insert it at.
  fn find(&self, id: ObjectId) -> Result<usize, usize> {
    self.rows.binary_search_by(|row| row.id.cmp(&id))
  }
}
