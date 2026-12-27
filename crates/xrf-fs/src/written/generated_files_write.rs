/// What writing generated files did to the pages already in the directory, each list sorted by path.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct GeneratedFilesWrite {
  /// Stale pages that were removed: an earlier run generated them, and this one does not.
  pub removed: Vec<String>,
  /// Pages the command did not generate, which a forced run left beside its own.
  pub kept: Vec<String>,
}
