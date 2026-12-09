use xrf_fs::HostRelativePath;

/// Two sources a build would write to one table, the earlier listed first, and the table below the output directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TranslationBuildCollision {
  pub existing: String,
  pub source: String,
  pub target: HostRelativePath,
}
