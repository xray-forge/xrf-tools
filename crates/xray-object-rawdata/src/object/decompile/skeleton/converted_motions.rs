use xray_editable_object::{EditableBonePart, EditableMotion};

/// Motions rebuilt by [`MotionConverter`](crate::object::decompile::skeleton::motion_converter::MotionConverter).
pub(crate) struct ConvertedMotions {
  pub(crate) motions: Vec<EditableMotion>,
  pub(crate) parts: Vec<EditableBonePart>,
  /// Whether a motion takes the length of its keys rather than the declared one (`MotionConverter::decode_runs`).
  pub(crate) is_lengthened: bool,
}
