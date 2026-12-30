/// Share of a shadow ray that passes an alpha texel of alpha `a`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RayAlpha {
  /// `1 - a`, as in xrDO_Light and xrAI.
  Linear,
  /// `1 - a²`, as in xrLC.
  Squared,
}
