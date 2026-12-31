use xrf_collections::{BTreeMap, BTreeSet};

/// Result of comparing the breakables of two builds of a level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LevelBreakableComparison {
  /// Difference of each part that the level's spawn places, by its path in the level's directory; `None` when its glass
  /// stands alike.
  pub(super) parts: BTreeMap<String, Option<String>>,
  /// Names of the breakables that place a part alike.
  pub(super) entities: BTreeSet<String>,
}
