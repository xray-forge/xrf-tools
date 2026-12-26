/// Pose a batch of spawned visuals is read in.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SpawnModelPose<'a> {
  /// Baked into the first frame of the named cycle, or of `idle` when none is named.
  Baked(Option<&'a str>),
  /// Skin and skeleton kept for the renderer to pose.
  Skinned,
}

impl<'a> SpawnModelPose<'a> {
  /// Returns the named cycle, if any.
  pub(crate) fn get_cycle(self) -> Option<&'a str> {
    match self {
      Self::Baked(cycle) => cycle,
      Self::Skinned => None,
    }
  }

  pub(crate) fn is_skinned(self) -> bool {
    matches!(self, Self::Skinned)
  }
}
