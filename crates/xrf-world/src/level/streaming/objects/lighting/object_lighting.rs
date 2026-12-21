/// Lighting progress of an object, which is placed only once settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectLighting {
  /// Not yet requested, as it is once the object's model is in; a first-person object's never is.
  Unsettled,
  /// Requested from the workers under this number, not yet taken.
  Estimating(u32),
  /// Settled; `None` when the level could not light it.
  Settled,
  /// Settled, and requested again under this number since a movable object moved away from where it was estimated.
  Updating(u32),
}

impl ObjectLighting {
  /// Returns whether its lighting is known, so it may stand.
  pub(crate) fn is_settled(self) -> bool {
    matches!(self, Self::Settled | Self::Updating(_))
  }
}
