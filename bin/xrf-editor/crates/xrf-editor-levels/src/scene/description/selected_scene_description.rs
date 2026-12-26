use serde::Serialize;
use xrf_vfs::XrayRoots;

use crate::scene::{
  SceneBuildParamsDescription, SceneCameraDescription, SceneFinding, SceneGameData, SceneSource, SceneToolDescription,
};

/// Open scene without its objects: its names, `.level` settings, part files and findings.
///
/// The tools' objects have queries of their own.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedSceneDescription {
  pub source: SceneSource,
  /// Name of the `.level`, which also names its part directory.
  pub name: String,
  /// Scene GUID, as `g0:g1`, which each of its parts carries.
  pub guid: String,
  /// Roots searched for the library objects its scene objects place.
  pub objects_roots: XrayRoots,
  /// Game data its textures and shaders are searched in.
  pub game: SceneGameData,
  /// Settings of `[build_params]`; absent when they do not read.
  pub build_params: Option<SceneBuildParamsDescription>,
  /// Editor camera; absent when `[camera]` does not read.
  pub camera: Option<SceneCameraDescription>,
  /// Tools with part files, in the editor's order, then the tools the editor does not save, by name.
  pub tools: Vec<SceneToolDescription>,
  /// Findings of the part files the editor would skip or refuse.
  pub findings: Vec<SceneFinding>,
}
