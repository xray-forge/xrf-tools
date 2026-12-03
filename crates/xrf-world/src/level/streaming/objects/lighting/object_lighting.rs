/// Lighting progress of an object, which is placed only once settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectLighting {
  /// Not yet handled: a spawn object's comes with its model, a hosted one's needs estimating.
  Unsettled,
  /// Requested from the workers, not yet taken.
  Estimating,
  /// Settled; `None` when the level could not light it.
  Settled,
  /// Settled, and requested again since a movable object moved away from where it was estimated.
  Updating,
}

impl ObjectLighting {
  /// Returns whether its lighting is known, so it may stand.
  pub(crate) fn is_settled(self) -> bool {
    matches!(self, Self::Settled | Self::Updating)
  }
}
