use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use xray_level::LevelAiIdentity;
use xray_object_rawdata::ProvenanceSidecar;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path;

use crate::provenance::level_scene_file::LevelSceneFile;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_game_spawn::LevelSceneGameSpawn;
use crate::provenance::level_scene_geometry::LevelSceneGeometry;
use crate::provenance::level_scene_inference::LevelSceneInference;
use crate::provenance::level_scene_library_object::LevelSceneLibraryObject;
use crate::provenance::level_scene_source::LevelSceneSource;

/// Sidecar of a decompiled scene, `<name>.level.xrf.json`: the compiled files read, the files written, and the choices
/// made.
///
/// It holds no host path, time or tool version, so decompiling the same level again writes the same sidecar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneProvenance {
  /// Name of the level.
  pub level: String,
  pub sources: Vec<LevelSceneSource>,
  pub files: Vec<LevelSceneFile>,
  pub inferred: Vec<LevelSceneInference>,
  pub findings: Vec<LevelSceneFinding>,
  /// Game spawn read, if one was given.
  pub game_spawn: Option<LevelSceneGameSpawn>,
  /// Static geometry, `None` when the level's directory had no `level.geom`.
  #[serde(default)]
  pub geometry: Option<LevelSceneGeometry>,
  /// Library objects the details plant, copied beside the scene's objects.
  #[serde(default)]
  pub detail_objects: Vec<LevelSceneLibraryObject>,
  /// Identity of the AI map, `None` when the level had none.
  ///
  /// A compile of the scene keeps it while the map's graph is unchanged, so a game spawn built against the level still
  /// loads.
  #[serde(default)]
  pub ai_map: Option<LevelAiIdentity>,
}

impl LevelSceneProvenance {
  /// Suffix of the sidecar after the name of the scene's main file.
  pub const SIDECAR_SUFFIX: &'static str = ProvenanceSidecar::SUFFIX;

  /// Creates the provenance of a scene of `level` without any records.
  pub fn new(level: impl Into<String>) -> Self {
    Self {
      level: level.into(),
      sources: Vec::new(),
      files: Vec::new(),
      inferred: Vec::new(),
      findings: Vec::new(),
      game_spawn: None,
      geometry: None,
      detail_objects: Vec::new(),
      ai_map: None,
    }
  }

  /// Reads a sidecar from `bytes`; `path` only names it in an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a scene's sidecar.
  pub fn read_from_bytes(bytes: &[u8], path: &Path) -> XrfResult<Self> {
    serde_json::from_slice(bytes)
      .map_err(|error| XrfError::invalid(format!("{} is not a scene's sidecar: {error}", format_path(path))))
  }

  /// Returns the sidecar's text.
  ///
  /// # Errors
  ///
  /// Returns an error when the provenance does not serialise, which does not happen in practice.
  pub fn to_json(&self) -> XrfResult<String> {
    ProvenanceSidecar::format_json(self)
  }

  /// Returns the path of the sidecar beside the main file `level`, `<level>.xrf.json`.
  pub fn sidecar_path(level: &Path) -> PathBuf {
    ProvenanceSidecar::get_path(level)
  }
}
