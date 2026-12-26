/// Test that finds the sun cascades a kind's dynamic casters land in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasterCulling {
  /// Cascades that shade a point the camera sees within the casters' reach, for the grass cards.
  Reach,
  /// Cascades that a movable object's bounds reach at the fit they draw at.
  Bounds,
}
