use serde::{Deserialize, Serialize};

use crate::geometry::level_geometry_stats::LevelGeometryStats;
use crate::provenance::level_scene_geometry_object::LevelSceneGeometryObject;
use crate::provenance::level_scene_instances::LevelSceneInstances;
use crate::provenance::level_scene_libraries::LevelSceneLibraries;
use crate::surfaces::level_surface_stats::LevelSurfaceStats;

/// Objects written for a scene's static geometry, and the counts of its decompile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneGeometry {
  /// Objects written, each with the compiled file it came from.
  pub objects: Vec<LevelSceneGeometryObject>,
  pub stats: LevelGeometryStats,
  /// Game material and compiler shader libraries read.
  #[serde(default)]
  pub libraries: LevelSceneLibraries,
  /// Counts and compiler shader choices of inferred surfaces, `None` where surfaces were not inferred.
  #[serde(default)]
  pub surfaces: Option<LevelSurfaceStats>,
  /// Library objects found in the static geometry, `None` where no library was searched.
  #[serde(default)]
  pub instances: Option<LevelSceneInstances>,
}
