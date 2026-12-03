/// How the sun's cascades find which of them a kind's dynamic casters land in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCasterCulling {
  /// Where the cascade shades a point the camera sees within the casters' reach, as the grass's cards.
  Reach,
  /// Where a movable object's bounds reach a fit the cascade draws at, as its own cull keeps them.
  Bounds,
}
