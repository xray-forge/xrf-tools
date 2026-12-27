use xrf_collections::HashMap;
use xrf_game_serialization::{StateKeySpace, StateSerialize};

use crate::origin::save_key::SaveKey;

/// Entries of one game data table at the time of a save, such as `effects`, so a load can find those that the game lost
/// or changed.
#[derive(Clone, Debug, Default, PartialEq, Eq, StateSerialize)]
pub struct SaveKeySpace {
  pub name: String,
  /// All entries, in index order.
  pub entries: Vec<SaveKey>,
}

impl SaveKeySpace {
  /// Lists the entries of `space`, with an empty name for one that has no key.
  pub fn of(space: &dyn StateKeySpace) -> Self {
    Self {
      name: space.get_space().to_owned(),
      entries: (0..space.get_count())
        .map(|index| SaveKey {
          name: space.find_key(index).unwrap_or_default().to_owned(),
          fingerprint: space.find_fingerprint(index),
        })
        .collect(),
    }
  }

  /// Returns the names of the entries that `other` lacks, or of all of them without an `other`.
  pub fn find_missing(&self, other: Option<&Self>) -> Vec<String> {
    let held: HashMap<&str, Option<u64>> = other.map(Self::index).unwrap_or_default();

    self
      .entries
      .iter()
      .filter(|entry| !held.contains_key(entry.name.as_str()))
      .map(|entry| entry.name.clone())
      .collect()
  }

  /// Returns the names of the entries that say something else in `other`.
  pub fn find_changed(&self, other: &Self) -> Vec<String> {
    let held: HashMap<&str, Option<u64>> = other.index();

    self
      .entries
      .iter()
      .filter(|entry| {
        held
          .get(entry.name.as_str())
          .is_some_and(|fingerprint| *fingerprint != entry.fingerprint)
      })
      .map(|entry| entry.name.clone())
      .collect()
  }

  /// Returns the fingerprint of each entry by its name.
  fn index(&self) -> HashMap<&str, Option<u64>> {
    self
      .entries
      .iter()
      .map(|entry| (entry.name.as_str(), entry.fingerprint))
      .collect()
  }
}
