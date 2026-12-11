use serde::{Deserialize, Serialize};

use crate::level::geometry::level_geometry_stats::LevelGeometryStats;
use crate::level::provenance::level_scene_instances::LevelSceneInstances;
use crate::level::provenance::level_scene_libraries::LevelSceneLibraries;
use crate::level::provenance::level_scene_surfaces::LevelSceneSurfaces;

/// The objects a scene's static geometry came back as, and what the decompile counted of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneGeometry {
  /// Each object written, by its path under `$objects$` without the extension.
  pub objects: Vec<String>,
  pub stats: LevelGeometryStats,
  /// The game material and compiler shader libraries read, whatever dressed the surfaces.
  #[serde(default)]
  pub libraries: LevelSceneLibraries,
  /// How the surfaces were dressed, where they were inferred.
  #[serde(default)]
  pub surfaces: Option<LevelSceneSurfaces>,
  /// The library objects found placed in the static geometry, where libraries were looked in.
  #[serde(default)]
  pub instances: Option<LevelSceneInstances>,
}
