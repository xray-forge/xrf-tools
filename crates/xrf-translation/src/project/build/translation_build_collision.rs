use xrf_fs::HostRelativePath;

/// Two sources that build to one table, the earlier listed first, and that table's path below the output directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TranslationBuildCollision {
  pub existing: String,
  pub source: String,
  pub target: HostRelativePath,
}
