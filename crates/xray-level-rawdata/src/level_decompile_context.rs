use xray_editable_level::EditableLevelGuid;

use crate::level_object_names::LevelObjectNames;

/// State shared by the conversions of one level: the scene's GUID, which each part carries, and the object names given
/// so far, unique across the scene.
#[derive(Clone, Debug)]
pub struct LevelDecompileContext {
  pub guid: EditableLevelGuid,
  pub names: LevelObjectNames,
}

impl LevelDecompileContext {
  /// Creates the context of a scene without any names given yet.
  pub fn new(guid: EditableLevelGuid) -> Self {
    Self {
      guid,
      names: LevelObjectNames::default(),
    }
  }
}
