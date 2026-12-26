/// Lighting progress of an object, which is placed only once settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectLighting {
  /// Not requested yet, because the object's model is not posted; always so for a first-person object.
  Unsettled,
  /// Requested under this number, not received yet.
  Estimating(u32),
  /// Known; the level may still have been unable to light the object.
  Settled,
  /// Known, and requested again under this number after a movable object moved away from its last estimate.
  Updating(u32),
}

impl ObjectLighting {
  /// Returns whether the lighting is known, so the object may be placed.
  pub(crate) fn is_settled(self) -> bool {
    matches!(self, Self::Settled | Self::Updating(_))
  }
}
