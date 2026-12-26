/// Direction in which a blend's weight moves, `CBlend::ECurvature`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnimationBlendState {
  /// Rising to full weight, then held there.
  Accrue,
  /// Falling to zero after another motion replaced it on its partition, then dropped.
  Falloff,
}
