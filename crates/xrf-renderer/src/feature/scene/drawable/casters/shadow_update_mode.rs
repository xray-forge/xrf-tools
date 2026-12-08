/// How often a kind's dynamic casters change, and so how often a cascade they land in draws them again.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowUpdateMode {
  /// Every frame, as the grass's swaying cards, `resolution` texels across: over the cascade's kept layer, copied into
  /// its map, where the map is that size; else into a layer of their own, cleared first, which the sun reads beside the
  /// map.
  EveryFrame { resolution: u32 },
  /// Only once the scene logs a change of them where the cascade reaches, as movable objects: over the cascade's kept
  /// layer, copied into its map.
  OnChange,
}

impl ShadowUpdateMode {
  /// Whether casters drawn so are drawn over a cascade's map `resolution` texels across, as a whole draw would draw
  /// them, rather than into a layer of their own: copied in and drawn over at the map's size, a layer of the same size
  /// read beside it would cost the sun's pass a second filter for the same picture.
  pub(crate) fn is_composed_at(self, resolution: u32) -> bool {
    match self {
      Self::EveryFrame { resolution: own } => own == resolution,
      Self::OnChange => true,
    }
  }
}
