use serde::Serialize;
use xrf_fs::format_portable_path;
use xrf_job::JobOutcome;
use xrf_texture::GenerateBumpResult;

/// Result of a bump pair generation.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TextureMakeBumpOutcome {
  /// Whether the pair was written or the run was cancelled.
  pub outcome: JobOutcome,
  /// Path of `<bump>.dds`, holding the normals and gloss.
  pub bump: String,
  /// Path of `<bump>#.dds`, holding the compression error and height.
  pub companion: String,
  /// Mean gloss of the surface, in `0..=1`.
  pub gloss_power: f32,
  /// Whether the gloss is too low for a visible specular response.
  pub is_gloss_too_dark: bool,
}

impl TextureMakeBumpOutcome {
  /// Converts a generation result, with file paths in the portable form.
  pub(crate) fn of(result: &GenerateBumpResult) -> Self {
    Self {
      outcome: result.outcome,
      bump: format_portable_path(&result.bump),
      companion: format_portable_path(&result.companion),
      gloss_power: result.gloss_power,
      is_gloss_too_dark: result.is_gloss_too_dark(),
    }
  }
}
