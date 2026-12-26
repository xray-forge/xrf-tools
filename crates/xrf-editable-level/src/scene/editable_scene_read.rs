use crate::scene::editable_level_scene::EditableLevelScene;
use crate::scene::editable_scene_part_file::EditableScenePartFile;

/// Result of [`EditableLevelScene::read_from_source`]: the scene, and every part file the read reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableSceneRead {
  pub scene: EditableLevelScene,
  /// Files reached, by tool in the scene's order, then by place.
  pub files: Vec<EditableScenePartFile>,
}

impl EditableSceneRead {
  /// Returns the files that stopped their tool.
  pub fn get_findings(&self) -> impl Iterator<Item = &EditableScenePartFile> {
    self.files.iter().filter(|file| file.finding.is_some())
  }
}
