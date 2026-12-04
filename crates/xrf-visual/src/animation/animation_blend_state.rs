/// Where a blend's weight is heading, `CBlend::ECurvature`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnimationBlendState {
  /// Rising toward full weight, and held there once reached.
  Accrue,
  /// Falling toward nothing, once another motion replaced it on its partition; it is dropped there.
  Falloff,
}
