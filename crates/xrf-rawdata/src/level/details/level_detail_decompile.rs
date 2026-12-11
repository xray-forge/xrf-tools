use xrf_editable_level::EditableDetailObjectTool;

use crate::level::provenance::level_scene_finding::LevelSceneFinding;
use crate::level::scene::level_scene_texture_file::LevelSceneTextureFile;

/// A level's details decompiled: the tool, where any model was found in the library, the found objects' textures cut
/// from the level's atlas, and the models and textures left out.
pub(crate) struct LevelDetailDecompile {
  pub(crate) tool: Option<EditableDetailObjectTool>,
  pub(crate) textures: Vec<LevelSceneTextureFile>,
  pub(crate) findings: Vec<LevelSceneFinding>,
}
