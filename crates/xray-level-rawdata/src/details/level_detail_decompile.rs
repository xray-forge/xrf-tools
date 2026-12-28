use xray_editable_level::EditableDetailObjectTool;

use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Decompiled details of a level: the tool if any model was found, the textures cut from the atlas, and the models and
/// textures refused.
pub(crate) struct LevelDetailDecompile {
  pub(crate) tool: Option<EditableDetailObjectTool>,
  pub(crate) textures: Vec<LevelSceneTextureFile>,
  pub(crate) findings: Vec<LevelSceneFinding>,
}
