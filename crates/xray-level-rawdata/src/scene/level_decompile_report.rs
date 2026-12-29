use serde::Serialize;

use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_inference::LevelSceneInference;
use crate::scene::level_decompile_game_spawn::LevelDecompileGameSpawn;
use crate::scene::level_decompile_geometry::LevelDecompileGeometry;
use crate::scene::level_decompile_report_tool::LevelDecompileReportTool;

/// Report of a decompile into a scene on disk ([`crate::LevelSceneDecompiler::decompile_to_path`]).
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileReport {
  pub source: String,
  pub destination: String,
  pub sidecar: String,
  /// Compiled files the scene came from.
  pub sources: Vec<String>,
  pub tools: Vec<LevelDecompileReportTool>,
  pub inferred: Vec<LevelSceneInference>,
  /// Items left out of the scene, such as an entity of an unknown class.
  pub findings: Vec<LevelSceneFinding>,
  /// Game spawn read, `None` where none was given.
  pub game_spawn: Option<LevelDecompileGameSpawn>,
  /// Root the scene's objects were written under.
  pub objects_root: String,
  /// Game textures root the textures were written under.
  pub textures_root: String,
  /// Number of textures that a build and compile of the scene need, the terrain images among them.
  pub textures: usize,
  /// Parts and objects of an earlier decompile that this forced one removed.
  pub removed: Vec<String>,
  /// Counts of the static geometry, `None` where the level had no `level.geom`.
  pub geometry: Option<LevelDecompileGeometry>,
}
