use serde::Serialize;
use xray_editable_level::EditableCustomObject;
use xrf_vfs::XraySearch;

use crate::scene::{SceneObjectId, SceneObjectProperties, SceneObjectTransform, SceneToolObject};

/// Object of a scene's object tool, with all its properties.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SceneObjectDescription {
  pub id: SceneObjectId,
  /// Name, unique within the scene.
  pub name: String,
  /// Name of its group; absent for an object of its tool's own part.
  pub group: Option<String>,
  /// `co_flags`: motion, grouping and the editor's other states.
  pub flags: u32,
  pub transform: SceneObjectTransform,
  pub properties: SceneObjectProperties,
}

impl SceneObjectDescription {
  /// Creates the description of an ungrouped object from its common fields `custom` and its kind's `properties`.
  pub(crate) fn new(id: SceneObjectId, custom: &EditableCustomObject, properties: SceneObjectProperties) -> Self {
    Self {
      id,
      name: custom.name.clone(),
      group: None,
      flags: custom.flags,
      transform: SceneObjectTransform::from(&custom.transform),
      properties,
    }
  }

  /// Describes an ungrouped typed object, looking for the library object it may place through `objects`.
  pub(crate) fn of(id: SceneObjectId, object: &impl SceneToolObject, objects: &XraySearch) -> Self {
    Self::new(id, object.get_custom(), object.describe(objects))
  }
}
