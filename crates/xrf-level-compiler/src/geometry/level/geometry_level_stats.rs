use serde::{Deserialize, Serialize};

/// Statistics of a geometry compile.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeometryLevelStats {
  /// Number of static visuals.
  pub visuals: usize,
  /// Triangles of the static visuals at full detail.
  pub triangles: usize,
  /// Number of progressive visuals, static and multi-use.
  pub progressive: usize,
  /// Number of multi-use placements.
  pub trees: usize,
  pub sectors: usize,
}
