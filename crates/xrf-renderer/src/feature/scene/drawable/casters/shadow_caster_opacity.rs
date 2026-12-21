/// How much of the sun a kind's dynamic casters take, and so what of a cascade they are drawn into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ShadowCasterOpacity {
  /// All of it, as movable objects: into the cascade's map over its kept layer, again once the scene logs a change of
  /// them where it reaches.
  Opaque,
  /// `strength` of it, as the grass's swaying cards: every frame into a translucent layer of the cascade's own, which
  /// the lookup weighs by it, as a map holds depth alone.
  Translucent { strength: f32 },
}

impl ShadowCasterOpacity {
  pub(crate) fn is_opaque(self) -> bool {
    self == Self::Opaque
  }
}
