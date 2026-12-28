use xray_editable_level::{EditableLevelGuid, EditableLevelScene};
use xrf_vfs::XrayRoots;

use crate::scene::{
  SceneBuildParamsDescription, SceneCameraDescription, SceneFinding, SceneGameData, SceneSource, SceneToolDescription,
  SelectedSceneDescription,
};

/// Open Level Editor scene: its `.level`, the parts the editor would load, and every part file with its findings.
///
/// Typed contents are read on first use into session parts (`SceneObjectsPart`, `SceneBinaryToolsPart`).
pub struct SelectedScene {
  pub source: SceneSource,
  /// Name of the `.level`, which also names its part directory.
  pub name: String,
  /// Roots the scene was opened in, kept for later reads.
  pub roots: XrayRoots,
  /// Roots searched for library objects.
  pub objects_roots: XrayRoots,
  /// Game data the scene is drawn with.
  pub game: SceneGameData,
  pub guid: EditableLevelGuid,
  /// The `.level` and each tool's parts in the editor's read order, without the parts the editor would skip.
  pub scene: EditableLevelScene,
  /// Tools with part files, in the editor's order, then the tools the editor does not save, by name.
  pub tools: Vec<SceneToolDescription>,
  /// Findings of the part files left out of [`Self::scene`].
  pub findings: Vec<SceneFinding>,
}

impl SelectedScene {
  /// Describes the scene without reading anything.
  pub fn describe(&self) -> SelectedSceneDescription {
    SelectedSceneDescription {
      source: self.source.clone(),
      name: self.name.clone(),
      guid: Self::format_guid(&self.guid),
      objects_roots: self.objects_roots.clone(),
      game: self.game.clone(),
      build_params: self
        .scene
        .level
        .get_build_params()
        .ok()
        .as_ref()
        .map(SceneBuildParamsDescription::from),
      camera: self
        .scene
        .level
        .get_camera()
        .ok()
        .as_ref()
        .map(SceneCameraDescription::from),
      tools: self.tools.clone(),
      findings: self.findings.clone(),
    }
  }

  /// Formats a scene GUID as `g0:g1`, the two words of the editor's `xrGUID`.
  pub fn format_guid(guid: &EditableLevelGuid) -> String {
    format!("{}:{}", guid.g0, guid.g1)
  }
}
