use std::path::PathBuf;

use xray_editable_level::EditableDetailObjectTool;
use xrf_collections::BTreeMap;

use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Decompiled details of a level: the tool if any model came back, the objects it plants, the textures cut from the
/// atlas, and the models and textures refused.
pub(crate) struct LevelDetailDecompile {
  pub(crate) tool: Option<EditableDetailObjectTool>,
  /// File of each library object the tool plants, by reference.
  pub(crate) library: BTreeMap<String, PathBuf>,
  /// Objects restored from the level for models that no library object draws.
  pub(crate) objects: Vec<LevelDecompiledObject>,
  pub(crate) textures: Vec<LevelSceneTextureFile>,
  pub(crate) findings: Vec<LevelSceneFinding>,
}
