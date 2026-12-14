/// How a batch of spawned visuals is read to stand.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SpawnModelPose<'a> {
  /// Baked into the first frame of a cycle, `idle` for none.
  Baked(Option<&'a str>),
  /// Its skin kept, its skeleton beside it for the renderer to pose.
  Skinned,
}

impl<'a> SpawnModelPose<'a> {
  /// The cycle a visual is read for, where one is named.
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
