use crate::feature::scene::statics::cull::static_cull_permutation::StaticCullPermutation;

/// View a shadow cull fills: a sun cascade, a light face kept while its casters are unchanged, the top-down water map,
/// a sun cascade keeping trees only where their shadows reach the camera, or the movable rows drawn into a sun cascade
/// each frame. All but the last skip movable rows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCull {
  Cascade,
  LightFace,
  Water,
  CascadeReceived,
  Movable,
}

impl ShadowCull {
  /// Number of kinds, one pipeline each.
  pub(crate) const COUNT: usize = 5;

  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// The cull's variant its pipelines are built with.
  pub(crate) const fn get_permutation(self) -> StaticCullPermutation {
    StaticCullPermutation {
      is_shadow: true,
      is_finest: matches!(self, Self::LightFace),
      is_water: matches!(self, Self::Water),
      is_received: matches!(self, Self::CascadeReceived),
      is_movable: matches!(self, Self::Movable),
    }
  }
}
