use xrf_collections::HashMap;
use xrf_game_objects::ObjectRecord;

/// Values indexed by spawn id. [`ObjectRecord::NO_SPAWN_ID`], which objects created during play carry, is never a key.
#[derive(Debug)]
pub struct SpawnIdIndex<T> {
  values: HashMap<u16, T>,
  /// Number of values with [`ObjectRecord::NO_SPAWN_ID`].
  unkeyed: usize,
}

impl<T> SpawnIdIndex<T> {
  /// Indexes `values` by `spawn_id`; the last of duplicates wins.
  pub fn new(values: impl IntoIterator<Item = T>, spawn_id: impl Fn(&T) -> u16) -> Self {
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

  /// Returns the value with `spawn_id`; `None` for [`ObjectRecord::NO_SPAWN_ID`] or an unknown id.
  pub fn find(&self, spawn_id: u16) -> Option<&T> {
    if spawn_id == ObjectRecord::NO_SPAWN_ID {
      return None;
    }

    self.values.get(&spawn_id)
  }

  /// Returns the number of values left out for carrying [`ObjectRecord::NO_SPAWN_ID`].
  pub fn count_unkeyed(&self) -> usize {
    self.unkeyed
  }
}
