use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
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
/// It names files by what they are called, never by a path, a time or a tool version, so the same level decompiled again
/// writes the same sidecar.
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
    }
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
