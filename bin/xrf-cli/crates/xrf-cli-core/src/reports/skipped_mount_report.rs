use serde::Serialize;
use xrf_vfs::XraySkippedMount;

/// Declared source that could not be opened, so nothing in the report covers it.
///
/// Commands name the field themselves, since `skipped` would collide with a skipped check verdict in a verification.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedMountReport {
  origin: String,
  path: String,
  reason: String,
}

impl SkippedMountReport {
  pub fn new(skipped: &XraySkippedMount) -> Self {
    Self {
      origin: skipped.origin.clone(),
      path: xrf_fs::format_portable_path(&skipped.path),
      reason: skipped.reason.clone(),
    }
  }

  pub fn list(skipped: &[XraySkippedMount]) -> Vec<Self> {
    skipped.iter().map(Self::new).collect()
  }
}
