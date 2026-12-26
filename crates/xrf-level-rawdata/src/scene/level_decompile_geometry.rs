use serde::Serialize;

use crate::geometry::level_geometry_stats::LevelGeometryStats;
use crate::scene::level_decompile_surfaces::LevelDecompileSurfaces;

/// Counts of the static geometry a decompile wrote.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileGeometry {
  /// Number of objects written.
  pub objects: usize,
  #[serde(flatten)]
  pub stats: LevelGeometryStats,
  /// Counts of the surfaces, `None` where they were not inferred.
  pub surfaces: Option<LevelDecompileSurfaces>,
}
