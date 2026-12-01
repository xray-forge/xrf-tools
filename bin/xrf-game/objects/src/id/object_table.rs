use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
use crate::id::id_entry::IdEntry;
use crate::id::object_id::ObjectId;
use crate::registry::object_release::ObjectRelease;

/// A sparse table of values by object id, for what only some objects hold at a time (who is online, what a system
/// keeps of the objects it acts on): its rows alone, kept in id order, so a walk visits as many rows as it holds
/// whatever the registry's size, in the same order every run, which a step that must repeat relies on. A lookup is a
/// binary search, and an insert or a remove moves the rows after it.
///
/// Each row keeps the whole id, its generation with its slot, so an id of a slot's earlier object finds nothing of the
/// object holding the slot now. A table kept outside the registry forgets what each release let go (`forget`), which
/// the state composing the tables hands it, so no row outlives its object.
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
  /// How many rows it holds, then each with its id, in id order.
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { rows } = self;

    rows.digest(hasher);
  }
}

impl<T> ObjectTable<T> {
  /// Puts `value` at `id`, answering what stood there for the same id.
  pub fn insert(&mut self, id: ObjectId, value: T) -> Option<T> {
    match self.find(id) {
      Ok(index) => Some(std::mem::replace(&mut self.rows[index].value, value)),
      Err(index) => {
        self.rows.insert(index, IdEntry { id, value });

        None
      }
    }
  }

  /// Takes the value at `id` out, answering it.
  pub fn remove(&mut self, id: ObjectId) -> Option<T> {
    let index: usize = self.find(id).ok()?;

    Some(self.rows.remove(index).value)
  }

  /// Takes out the row of every object `released` let go, in one walk of the table.
  pub fn forget(&mut self, released: &ObjectRelease) {
    if released.is_empty() {
      return;
    }

    self.rows.retain(|row| !released.contains(row.id));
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

  /// How many values it holds.
  pub fn len(&self) -> usize {
    self.rows.len()
  }

  pub fn is_empty(&self) -> bool {
    self.rows.is_empty()
  }

  /// Every value with its id, in id order.
  pub fn iter(&self) -> impl Iterator<Item = (ObjectId, &T)> {
    self.rows.iter().map(|row| (row.id, &row.value))
  }

  /// Every value with its id, in id order, to change.
  pub fn iter_mut(&mut self) -> impl Iterator<Item = (ObjectId, &mut T)> {
    self.rows.iter_mut().map(|row| (row.id, &mut row.value))
  }

  /// Where `id`'s row stands, or where it would be put to keep the rows in id order.
  fn find(&self, id: ObjectId) -> Result<usize, usize> {
    self.rows.binary_search_by(|row| row.id.cmp(&id))
  }
}
