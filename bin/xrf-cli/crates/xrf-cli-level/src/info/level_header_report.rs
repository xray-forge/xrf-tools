use serde::Serialize;
use xray_level::LevelFile;

/// Compiler version and quality stamped into the level.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelHeaderReport {
  xrlc_quality: u16,
  xrlc_version: u16,
}

impl LevelHeaderReport {
  pub(crate) fn of(level: &LevelFile) -> Self {
    Self {
      xrlc_quality: level.header.xrlc_quality,
      xrlc_version: level.header.xrlc_version,
    }
  }
}
