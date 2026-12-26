use crate::level::editable_level_guid::EditableLevelGuid;

/// Part file reached by a scene read: a part of its tool, or the file that stopped the tool, with the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableScenePartFile {
  /// Name of the tool and the file's place among its files, `<tool>.part` being 0.
  pub tool: String,
  pub index: usize,
  pub name: String,
  /// Size in bytes, 0 where the file was not read.
  pub size: u64,
  /// Scene GUID of the file, where it read as a part.
  pub guid: Option<EditableLevelGuid>,
  /// Reason the file stopped its tool, `None` for a part that was kept.
  pub finding: Option<String>,
}
