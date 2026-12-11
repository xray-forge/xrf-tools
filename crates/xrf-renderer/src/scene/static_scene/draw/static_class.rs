/// How a static draw is shaded, which is what splits draws into batches beside their layout.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticClass {
  /// Every texel written into the G-buffer.
  Opaque,
  /// A terrain, every texel written into the G-buffer by its blended detail layers: drawn by a shader specialised to
  /// it, which no other surface's shading burdens, and which burdens no other surface's.
  Terrain,
  /// Texels at or below the surface's alpha reference killed.
  CutOut,
  /// Drawn over the lit frame by the water's own pass, casting no shadow.
  Water,
  /// Blended, added or multiplied over the lit frame by the translucency pass, casting no shadow.
  Translucent,
  /// A wall mark, composited into the G-buffer's albedo before any light, casting no shadow.
  Wallmark,
  /// Drawn as `Translucent` is, but strictly sorted (`mapSorted`): drawn back to front from the view's own list
  /// after the particles, never as the cull lists it.
  Sorted,
}

impl StaticClass {
  pub(crate) const ALL: [Self; 7] = [
    Self::Opaque,
    Self::Terrain,
    Self::CutOut,
    Self::Water,
    Self::Translucent,
    Self::Wallmark,
    Self::Sorted,
  ];

  pub(crate) const fn get_index(self) -> usize {
    match self {
      Self::Opaque => 0,
      Self::Terrain => 1,
      Self::CutOut => 2,
      Self::Water => 3,
      Self::Translucent => 4,
      Self::Wallmark => 5,
      Self::Sorted => 6,
    }
  }

  /// Whether it is translucent, drawn over the lit frame in the cull's order or the view's sorted one.
  pub(crate) const fn is_translucent(self) -> bool {
    matches!(self, Self::Translucent | Self::Sorted)
  }

  /// Whether it is drawn into the G-buffer and casts shadows.
  pub(crate) const fn is_deferred(self) -> bool {
    matches!(self, Self::Opaque | Self::Terrain | Self::CutOut)
  }
}
