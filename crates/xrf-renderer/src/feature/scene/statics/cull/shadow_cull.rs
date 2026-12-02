use crate::feature::scene::statics::cull::static_cull_permutation::StaticCullPermutation;

/// Which view a shadow-style cull fills: a sun cascade, a light's face kept while nothing it casts from changes, an
/// overhead map of the level's water, which keeps its water alone, a sun cascade whose trees are redrawn often enough
/// to keep them only where their shadows can fall in the camera's view, or the movable rows alone, drawn into a sun
/// cascade every frame. All but the last leave the movable rows out.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCull {
  Cascade,
  LightFace,
  Water,
  CascadeReceived,
  Movable,
}

impl ShadowCull {
  /// The kinds there are, which a pipeline is made for each.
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
