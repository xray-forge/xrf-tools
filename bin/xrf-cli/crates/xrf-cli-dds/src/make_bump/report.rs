use std::path::Path;

use serde::Serialize;
use xrf_texture::{GenerateBumpFormat, GenerateBumpResult};

use crate::dds_compatibility_report::DdsCompatibilityReport;

/// Report of `dds make-bump`: the generated pair and its gloss.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DdsMakeBumpReport {
  /// Height map the relief was read from.
  source: String,
  /// File of the normals and the gloss.
  bump: String,
  /// File of the compression error and the height.
  companion: String,
  /// Format of both files, which the error plane was measured against.
  format: String,
  /// Support of the format by each renderer.
  compatibility: Vec<DdsCompatibilityReport>,
  /// Mean gloss over the whole surface, from 0 to 1.
  gloss_power: f32,
  /// Whether the gloss is too dark to show a specular response, which is reported but not a failure.
  is_gloss_too_dark: bool,
}

impl DdsMakeBumpReport {
  pub(crate) fn new(source: &Path, format: GenerateBumpFormat, result: &GenerateBumpResult) -> Self {
    Self {
      source: xrf_fs::format_portable_path(source),
      bump: xrf_fs::format_portable_path(&result.bump),
      companion: xrf_fs::format_portable_path(&result.companion),
      format: format.to_candidate().label().to_owned(),
      compatibility: DdsCompatibilityReport::list_all(format.to_candidate()),
      gloss_power: result.gloss_power,
      is_gloss_too_dark: result.is_gloss_too_dark(),
    }
  }
}
