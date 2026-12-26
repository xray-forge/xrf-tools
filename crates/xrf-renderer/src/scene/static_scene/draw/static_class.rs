/// Blending class of a static draw, which splits draws into batches with their layout and material type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticClass {
  /// Writes every texel into the G-buffer.
  Opaque,
  /// Discards texels at or below the surface's alpha reference.
  CutOut,
  /// Drawn over the lit frame by the water's own pass, casting no shadow.
  Water,
  /// Blended, added or multiplied over the lit frame by the translucency pass, casting no shadow.
  Translucent,
  /// Wall mark, composited into the G-buffer's albedo before lighting, casting no shadow.
  Wallmark,
  /// Strictly sorted translucency (`mapSorted`), drawn back to front from the view's own list after the particles.
  Sorted,
}

impl StaticClass {
  pub(crate) const ALL: [Self; 6] = [
    Self::Opaque,
    Self::CutOut,
    Self::Water,
    Self::Translucent,
    Self::Wallmark,
    Self::Sorted,
  ];

  pub(crate) const fn get_index(self) -> usize {
    match self {
      Self::Opaque => 0,
      Self::CutOut => 1,
      Self::Water => 2,
      Self::Translucent => 3,
      Self::Wallmark => 4,
      Self::Sorted => 5,
    }
  }

  /// Returns whether the class is drawn over the lit frame, in the cull's order or the view's sorted one.
  pub(crate) const fn is_translucent(self) -> bool {
    matches!(self, Self::Translucent | Self::Sorted)
  }

  /// Returns whether the class is drawn into the G-buffer and casts shadows.
  pub(crate) const fn is_deferred(self) -> bool {
    matches!(self, Self::Opaque | Self::CutOut)
  }
}
