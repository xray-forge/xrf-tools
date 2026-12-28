use crate::tool::wallmark::editable_wallmark::EditableWallmark;

/// Decals sharing one shader and texture, `ESceneWallmarkTool::wm_slot`.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableWallmarkSlot {
  /// Name of the blender in `shaders.xr`.
  pub shader: String,
  pub texture: String,
  pub marks: Vec<EditableWallmark>,
}
