use xrf_collections::{BTreeMap, BTreeSet};

/// Keys whose entry says something else than when a save was made, by key space, for a load to reconcile the save with.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StateKeyChanges {
  spaces: BTreeMap<String, BTreeSet<String>>,
}

impl StateKeyChanges {
  /// Adds the changed `keys` of `space`.
  pub fn add(&mut self, space: &str, keys: impl IntoIterator<Item = String>) {
    self.spaces.entry(String::from(space)).or_default().extend(keys);
  }

  /// Returns the changed keys of `space`, sorted.
  pub fn iter(&self, space: &str) -> impl Iterator<Item = &str> {
    self.spaces.get(space).into_iter().flatten().map(String::as_str)
  }
}
