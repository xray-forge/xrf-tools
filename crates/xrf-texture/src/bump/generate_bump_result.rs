use std::path::PathBuf;

use xrf_job::JobOutcome;

/// Result of generating a bump pair.
#[derive(Clone, Debug, PartialEq)]
pub struct GenerateBumpResult {
  /// Whether the run finished or was cancelled; a cancelled run wrote neither half.
  pub outcome: JobOutcome,
  /// Path of the normals and gloss, `<bump>.dds`.
  pub bump: PathBuf,
  /// Path of the compression error and the height, `<bump>#.dds`.
  pub companion: PathBuf,
  /// Number of levels in each half, base included; zero for a cancelled run.
  pub mipmap_levels: u32,
  /// Mean gloss of the surface, in `0..=1`.
  pub gloss_power: f32,
}

impl GenerateBumpResult {
  /// Mean gloss below which the SDK returns `-1000`, "Invalid gloss mask", but keeps the files it wrote.
  pub const MINIMUM_GLOSS_POWER: f32 = 0.1;

  /// Returns whether the gloss is too dark for a visible specular response; the pair is written anyway, as in the SDK.
  pub fn is_gloss_too_dark(&self) -> bool {
    self.gloss_power < Self::MINIMUM_GLOSS_POWER
  }
}
