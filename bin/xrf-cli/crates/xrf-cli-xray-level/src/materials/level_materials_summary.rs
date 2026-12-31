use serde::Serialize;

/// Summary of the level's drawn area.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelMaterialsSummary {
  /// Number of shader table entries that drawable visuals use.
  pub surfaces: usize,
  /// Area of every drawable visual, in square metres.
  pub area: f64,
  /// Share of the area that lies on a collision face.
  pub covered_share: f64,
  /// Number of game materials that surfaces lie on.
  pub materials: usize,
  /// Number of visuals whose geometry could not be read.
  pub unread_visuals: usize,
}
