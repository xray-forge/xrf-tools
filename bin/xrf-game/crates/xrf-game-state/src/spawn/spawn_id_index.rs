use xray_spawn::SpawnId;
use xrf_collections::HashMap;

/// Values indexed by spawn id. [`SpawnId::NONE`], which objects created during play carry, is never a key.
#[derive(Debug)]
pub struct SpawnIdIndex<T> {
  values: HashMap<SpawnId, T>,
  /// Number of values with [`SpawnId::NONE`].
  unkeyed: usize,
}

impl<T> SpawnIdIndex<T> {
  /// Indexes `values` by `spawn_id`; the last of duplicates wins.
  pub fn new(values: impl IntoIterator<Item = T>, spawn_id: impl Fn(&T) -> SpawnId) -> Self {
    let mut index: Self = Self {
      values: HashMap::new(),
      unkeyed: 0,
    };

    for value in values {
      match spawn_id(&value) {
        SpawnId::NONE => index.unkeyed += 1,
        id => {
          index.values.insert(id, value);
        }
      }
    }

    index
  }

  /// Returns the value with `spawn_id`; `None` for [`SpawnId::NONE`] or an unknown id.
  pub fn find(&self, spawn_id: SpawnId) -> Option<&T> {
    if spawn_id == SpawnId::NONE {
      return None;
    }

    self.values.get(&spawn_id)
  }

  /// Returns the number of values left out for carrying [`SpawnId::NONE`].
  pub fn count_unkeyed(&self) -> usize {
    self.unkeyed
  }
}
