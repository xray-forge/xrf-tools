/// Spawn groups left out of a scene, one bit per group from the lowest. Group zero, for objects without a group, is
/// always shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct HiddenSpawnGroups {
  bits: u32,
}

impl HiddenSpawnGroups {
  /// Returns this set with `group` added.
  #[must_use]
  pub(crate) const fn with(self, group: u32) -> Self {
    Self {
      bits: self.bits | Self::get_bit(group),
    }
  }

  /// Returns whether a group's objects are in the scene.
  pub(crate) const fn is_shown(self, group: u32) -> bool {
    self.bits & Self::get_bit(group) == 0
  }

  /// Returns the bit of a group, or zero for group zero.
  const fn get_bit(group: u32) -> u32 {
    match group {
      0 => 0,
      group => 1 << (group - 1),
    }
  }
}
