use crate::part::editable_level_part::EditableLevelPart;

/// Part files of one tool: `<name>.part`, then `<name>.part1`, `<name>.part2` and on for a tool that saves several, as
/// the group tool does (`EScene::SaveToolLTX`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableSceneTool {
  /// Class name of the tool and of its files, such as `scene_object`, `spawn` or `ai_map`.
  pub name: String,
  pub parts: Vec<EditableLevelPart>,
}

impl EditableSceneTool {
  /// Returns the file name of the part at `index`: `<name>.part` for the first, then with its number.
  pub fn get_file_name(&self, index: usize) -> String {
    if index == 0 {
      format!("{}.{}", self.name, EditableLevelPart::EXTENSION)
    } else {
      format!("{}.{}{index}", self.name, EditableLevelPart::EXTENSION)
    }
  }
}
