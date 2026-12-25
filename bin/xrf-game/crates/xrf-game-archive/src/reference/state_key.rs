use crate::digest::state_hasher::StateHasher;

/// A reference into a table of game data (`StateKeySpace`): its entry's index, which holds only within one game, and
/// what the digest takes for it.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StateKey {
  index: u32,
  digest: u64,
}

impl StateKey {
  /// The entry `key` at `index` of a table read from data. It digests by its name, so entries added beside it move no
  /// digest of a state that does not name them.
  pub fn named(index: u32, key: &str) -> Self {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_bytes(key.as_bytes());

    Self {
      index,
      digest: hasher.get_hash(),
    }
  }

  /// The entry at `index` of a table whose order the code fixes. It digests by that index.
  pub fn fixed(index: u32) -> Self {
    Self {
      index,
      digest: u64::from(index),
    }
  }

  /// Returns the entry's index in its table.
  pub fn get_index(self) -> u32 {
    self.index
  }

  /// Returns what the digest takes for the entry.
  pub(crate) fn get_digest(self) -> u64 {
    self.digest
  }
}
