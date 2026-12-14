use xrf_collections::HashSet;
use xrf_game_archive::{Archived, StateKeySpace};

/// One key space a save names game data by, as `effects`, with every key the game held in it: a load compares them
/// with its own to say which the save names that this game no longer has.
#[derive(Clone, Debug, Default, PartialEq, Eq, Archived)]
pub struct SaveKeySpace {
  pub name: String,
  /// Every key, in index order.
  pub keys: Vec<String>,
}

impl SaveKeySpace {
  /// Lists `space`'s keys, an entry the space cannot name written as empty.
  pub fn of(space: &dyn StateKeySpace) -> Self {
    Self {
      name: space.get_space().to_owned(),
      keys: (0..space.get_count())
        .map(|index| space.find_key(index).unwrap_or_default().to_owned())
        .collect(),
    }
  }

  /// Returns the keys this space holds that `other` does not, all of them when there is no `other`.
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
