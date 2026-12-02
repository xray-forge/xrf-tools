/// Lighting progress of an object, which is placed only once settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectLighting {
  /// Not yet handled: a spawn object's comes with its model, a hosted one's needs estimating.
  Unsettled,
  /// Requested from the workers, not yet taken.
  Estimating,
  /// Settled; `None` when the level could not light it.
  Settled,
}
