use serde::Serialize;

use crate::level::provenance::level_scene_finding::LevelSceneFinding;
use crate::level::provenance::level_scene_inference::LevelSceneInference;
use crate::level::scene::level_decompile_game_spawn::LevelDecompileGameSpawn;
use crate::level::scene::level_decompile_geometry::LevelDecompileGeometry;
use crate::level::scene::level_decompile_report_tool::LevelDecompileReportTool;

/// What a decompile into a scene on disk wrote ([`crate::LevelSceneDecompiler::decompile_to_path`]), as the front-ends
/// report it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileReport {
  pub source: String,
  pub destination: String,
  pub sidecar: String,
  /// The compiled files the scene came from.
  pub sources: Vec<String>,
  pub tools: Vec<LevelDecompileReportTool>,
  pub inferred: Vec<LevelSceneInference>,
  /// What the scene leaves out, such as an entity of a class the decompile cannot type.
  pub findings: Vec<LevelSceneFinding>,
  /// The game spawn read, where one was; the sidecar lists what is counted here.
  pub game_spawn: Option<LevelDecompileGameSpawn>,
  /// The objects root the scene's objects were written under.
  pub objects_root: String,
  /// The game textures root the objects' textures were written under, and how many.
  pub textures_root: String,
  pub textures: usize,
  /// The parts and objects of the level's own an earlier decompile wrote and this forced one does not, removed.
  pub removed: Vec<String>,
  /// The static geometry, counted, where the level held `level.geom`; the sidecar lists each object.
  pub geometry: Option<LevelDecompileGeometry>,
}
