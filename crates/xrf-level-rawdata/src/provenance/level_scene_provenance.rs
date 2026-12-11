use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;
use xrf_level::LevelAiIdentity;
use xrf_object_rawdata::ProvenanceSidecar;

use crate::provenance::level_scene_file::LevelSceneFile;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_game_spawn::LevelSceneGameSpawn;
use crate::provenance::level_scene_geometry::LevelSceneGeometry;
use crate::provenance::level_scene_inference::LevelSceneInference;
use crate::provenance::level_scene_source::LevelSceneSource;

/// The sidecar written beside a decompiled scene, `<name>.level.xrf.json`: the compiled files it came
/// from, every file it wrote and from what, and what in it was chosen rather than read.
///
/// It names files by what they are called, never by a path, a time or a tool version, so the same level decompiled
/// again writes the same sidecar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneProvenance {
  /// The level's name.
  pub level: String,
  pub sources: Vec<LevelSceneSource>,
  pub files: Vec<LevelSceneFile>,
  pub inferred: Vec<LevelSceneInference>,
  pub findings: Vec<LevelSceneFinding>,
  /// The game spawn read, where one was given.
  pub game_spawn: Option<LevelSceneGameSpawn>,
  /// The static geometry, where the level's directory held `level.geom`.
  #[serde(default)]
  pub geometry: Option<LevelSceneGeometry>,
  /// The identity of the AI map, where the level's directory held one: a compile of the scene keeps it while nobody
  /// changed the map's graph, so a game spawn built against the level still loads it.
  #[serde(default)]
  pub ai_map: Option<LevelAiIdentity>,
}

impl LevelSceneProvenance {
  /// What the sidecar's name adds to its scene's main file's, `<name>.level.xrf.json`.
  pub const SIDECAR_SUFFIX: &'static str = ProvenanceSidecar::SUFFIX;

  /// The provenance of a decompiled scene of `level`, recording no source, file or finding yet.
  pub fn new(level: impl Into<String>) -> Self {
    Self {
      level: level.into(),
      sources: Vec::new(),
      files: Vec::new(),
      inferred: Vec::new(),
      findings: Vec::new(),
      game_spawn: None,
      geometry: None,
      ai_map: None,
    }
  }

  /// The provenance a sidecar's `bytes` hold, the sidecar at `path` as an error names it.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a scene's sidecar.
  pub fn read_from_bytes(bytes: &[u8], path: &Path) -> XrfResult<Self> {
    serde_json::from_slice(bytes)
      .map_err(|error| XrfError::invalid(format!("{} is not a scene's sidecar: {error}", format_path(path))))
  }

  /// The sidecar's text.
  ///
  /// # Errors
  ///
  /// Returns an error when the provenance does not serialise, which it always does.
  pub fn to_json(&self) -> XrfResult<String> {
    ProvenanceSidecar::format_json(self)
  }

  /// Where the sidecar of the scene whose main file is `level` stands: `<level>.xrf.json`, beside it.
  pub fn sidecar_path(level: &Path) -> PathBuf {
    ProvenanceSidecar::get_path(level)
  }
}
