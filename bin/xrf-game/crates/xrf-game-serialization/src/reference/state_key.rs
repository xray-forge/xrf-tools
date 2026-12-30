use crate::digest::state_hasher::StateHasher;

/// Reference to an entry of a game data table: its index, valid within one game only, and its digest.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StateKey {
  index: u32,
  digest: u64,
}

impl StateKey {
  /// Creates the key of entry `key` at `index` in a table read from data.
  ///
  /// Its digest is the hash of the name, so entries added to the table change no digest of a state that does not use
  /// them.
  pub fn named(index: u32, key: &str) -> Self {
    let mut hasher: StateHasher = StateHasher::default();

    hasher.write_bytes(key.as_bytes());

    Self {
      index,
      digest: hasher.get_hash(),
    }
  }

  /// Creates the key of the entry at `index` in a table whose order the code fixes. Its digest is the index.
  pub const fn fixed(index: u32) -> Self {
    Self {
      index,
      digest: index as u64,
    }
  }

  /// Returns the entry's index in its table.
  pub fn get_index(self) -> u32 {
    self.index
  }

  /// Returns the entry's digest, which is the same in every game that has the entry.
  pub fn get_digest(self) -> u64 {
    self.digest
  }
}
