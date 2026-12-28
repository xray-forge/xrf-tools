use xray_animation_envelope::AnimationEnvelope;

/// Position and rotation of one bone keyed over time, `st_BoneMotion`.
#[derive(Clone, Debug, PartialEq)]
pub struct EditableBoneMotion {
  /// Name of the bone; the SDK matches it to the skeleton ignoring case. Version 4 stored none, so the bone's index
  /// stands in.
  pub name: String,
  pub flags: u8,
  /// Position `x`, `y`, `z`, then rotation heading, pitch and bank, in `EChannelType`'s order.
  pub channels: [AnimationEnvelope; 6],
}

impl EditableBoneMotion {
  /// `flWorldOrient`: the bone keeps its world orientation instead of turning with its parent.
  pub const WORLD_ORIENT_FLAG: u8 = 1 << 0;

  pub const POSITION_X: usize = 0;
  pub const POSITION_Y: usize = 1;
  pub const POSITION_Z: usize = 2;
  pub const ROTATION_HEADING: usize = 3;
  pub const ROTATION_PITCH: usize = 4;
  pub const ROTATION_BANK: usize = 5;

  /// Returns whether the bone keeps its world orientation.
  pub fn is_world_oriented(&self) -> bool {
    self.flags & Self::WORLD_ORIENT_FLAG != 0
  }
}
