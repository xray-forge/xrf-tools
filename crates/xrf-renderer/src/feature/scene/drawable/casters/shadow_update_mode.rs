/// How often a kind's dynamic casters change, and so how often a cascade they land in draws them again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowUpdateMode {
  /// Every frame, as the grass's swaying cards.
  EveryFrame,
  /// Only once the scene logs a change of them where the cascade reaches, as movable objects.
  OnChange,
}
