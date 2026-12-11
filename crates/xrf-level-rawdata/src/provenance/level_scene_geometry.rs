use serde::{Deserialize, Serialize};

use crate::geometry::level_geometry_stats::LevelGeometryStats;
use crate::provenance::level_scene_geometry_object::LevelSceneGeometryObject;
use crate::provenance::level_scene_instances::LevelSceneInstances;
use crate::provenance::level_scene_libraries::LevelSceneLibraries;
use crate::surfaces::level_surface_stats::LevelSurfaceStats;

/// The objects a scene's static geometry came back as, and what the decompile counted of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneGeometry {
  /// Each object written, and the compiled file it came from.
  pub objects: Vec<LevelSceneGeometryObject>,
  pub stats: LevelGeometryStats,
  /// The game material and compiler shader libraries read, whatever dressed the surfaces.
  #[serde(default)]
  pub libraries: LevelSceneLibraries,
  /// How the surfaces were dressed, and every compiler shader chosen with why, where they were inferred.
  #[serde(default)]
  pub surfaces: Option<LevelSurfaceStats>,
  /// The library objects found placed in the static geometry, where libraries were looked in.
  #[serde(default)]
  pub instances: Option<LevelSceneInstances>,
}
