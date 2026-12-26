use xrf_collections::HashSet;
use xrf_game_archive::{Archived, StateKeySpace};

/// Keys of one game data table at the time of a save, such as `effects`, so a load can find the ones the game lost.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveKeySpace {
  pub name: String,
  /// All keys, in index order.
  pub keys: Vec<String>,
}

impl SaveKeySpace {
  /// Lists the keys of `space`, with an empty one for an entry that has none.
  pub fn of(space: &dyn StateKeySpace) -> Self {
    Self {
      name: space.get_space().to_owned(),
      keys: (0..space.get_count())
        .map(|index| space.find_key(index).unwrap_or_default().to_owned())
        .collect(),
    }
  }

  /// Returns the keys of this space that `other` lacks, or all of them without an `other`.
  pub fn find_missing(&self, other: Option<&Self>) -> Vec<String> {
    match other {
      None => self.keys.clone(),
      Some(other) => {
        let held: HashSet<&str> = other.keys.iter().map(String::as_str).collect();

        self
          .keys
          .iter()
          .filter(|key| !held.contains(key.as_str()))
          .cloned()
          .collect()
      }
    }
  }
}
