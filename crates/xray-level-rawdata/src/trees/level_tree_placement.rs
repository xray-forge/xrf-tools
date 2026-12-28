use xray_editable_level::EditableObjectTransform;

/// Placed tree: its model's reference, the mesh its sector names, its transform and its sector.
pub(crate) struct LevelTreePlacement {
  pub(crate) reference: String,
  pub(crate) mesh: String,
  pub(crate) transform: EditableObjectTransform,
  pub(crate) sector: u16,
}
