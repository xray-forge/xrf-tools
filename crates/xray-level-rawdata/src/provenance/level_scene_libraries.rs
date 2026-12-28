use serde::{Deserialize, Serialize};

use crate::provenance::level_scene_source::LevelSceneSource;

/// Libraries the static geometry was decompiled with, each `None` where it was not read.
///
/// They dress inferred surfaces, tell the ladders and breakables of placed library objects, and name those objects'
/// surfaces.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneLibraries {
  #[serde(default)]
  pub game_materials: Option<LevelSceneSource>,
  #[serde(default)]
  pub compiler_shaders: Option<LevelSceneSource>,
}
