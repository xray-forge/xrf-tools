use std::collections::HashMap;

use xrf_game_objects::ObjectRecord;

/// Spawn values indexed by spawn id. [`ObjectRecord::NO_SPAWN_ID`], carried by objects created during play, is never a
/// key, so no created object takes a spawned one's place.
#[derive(Debug)]
pub(crate) struct SpawnIdIndex<T> {
  values: HashMap<u16, T>,
  /// Values carrying the unkeyed id.
  unkeyed: usize,
}

impl<T> SpawnIdIndex<T> {
  /// Indexes `values` by `spawn_id`; the last of duplicates wins.
  pub(crate) fn new(values: impl IntoIterator<Item = T>, spawn_id: impl Fn(&T) -> u16) -> Self {
    let mut index: Self = Self {
      values: HashMap::new(),
      unkeyed: 0,
    };

    for value in values {
      match spawn_id(&value) {
        ObjectRecord::NO_SPAWN_ID => index.unkeyed += 1,
        id => {
          index.values.insert(id, value);
        }
      }
    }

    index
  }

  /// Finds the value carrying `spawn_id`; `None` for [`ObjectRecord::NO_SPAWN_ID`] or an unknown id.
  pub(crate) fn find(&self, spawn_id: u16) -> Option<&T> {
    if spawn_id == ObjectRecord::NO_SPAWN_ID {
      return None;
    }

    self.values.get(&spawn_id)
  }

  /// Returns how many values carried [`ObjectRecord::NO_SPAWN_ID`] and were left out.
  pub(crate) fn count_unkeyed(&self) -> usize {
    self.unkeyed
  }
}
