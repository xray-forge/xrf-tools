/// Share of the sun a kind's dynamic casters block, which decides where in a cascade they are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ShadowCasterOpacity {
  /// All of it, as movable objects: drawn into the cascade's map over its kept layer, and again when the scene logs a
  /// change of them within its reach.
  Opaque,
  /// `strength` of it, as grass cards: drawn on a cadence of their own (`TranslucentCadence`) into a translucent layer
  /// of the cascade's own, since a map holds depth alone.
  Translucent { strength: f32 },
}

impl ShadowCasterOpacity {
  pub(crate) fn is_opaque(self) -> bool {
    self == Self::Opaque
  }
}
