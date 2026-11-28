use std::collections::HashMap;

use xrf_game_objects::ObjectRecord;

/// Values of the spawn found by the spawn id each carries. [`ObjectRecord::NO_SPAWN_ID`], which every object the game
/// creates during play carries, is never a key: a value carrying it is left out, and a record carrying it finds
/// nothing, so no created object takes a spawned one's place.
#[derive(Debug)]
pub(crate) struct SpawnIdIndex<T> {
  values: HashMap<u16, T>,
  /// How many values carried the id no record of the spawn may be found by.
  unkeyed: usize,
}

impl<T> SpawnIdIndex<T> {
  /// `values` by the spawn id `spawn_id` reads off each; of two carrying one id, the last.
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

  /// The value carrying `spawn_id`, none for [`ObjectRecord::NO_SPAWN_ID`] or an id no value carries.
  pub(crate) fn find(&self, spawn_id: u16) -> Option<&T> {
    if spawn_id == ObjectRecord::NO_SPAWN_ID {
      return None;
    }

    self.values.get(&spawn_id)
  }

  /// How many values carried [`ObjectRecord::NO_SPAWN_ID`] and were left out.
  pub(crate) fn count_unkeyed(&self) -> usize {
    self.unkeyed
  }
}
