use xray_editable_level::{EditableObjectTransform, EditableSceneObject};
use xrf_extension::XrayExtension;

use crate::scene::{SceneObjectId, SceneRenderSpace};

/// Drawn scene object: its library object, found in the objects roots, and its transform.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SceneDrawnObject {
  pub id: SceneObjectId,
  /// Library object it places, which names its model.
  pub reference: String,
  pub transform: EditableObjectTransform,
  /// Path of its `.object` below the objects roots.
  pub logical_path: String,
}

impl SceneDrawnObject {
  /// Returns the path of the `.object` below the objects roots: the reference plus the extension.
  pub(crate) fn format_object_path(object: &EditableSceneObject) -> String {
    format!("{}.{}", object.reference, XrayExtension::Object.as_str())
  }

  /// Returns the object's transform in renderer space, as sixteen column-major floats.
  pub(crate) fn get_render_transform(&self) -> [f32; 16] {
    SceneRenderSpace::place(&self.transform)
  }
}
