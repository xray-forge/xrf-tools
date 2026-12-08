use crate::feature::scene::statics::cull::static_cull_permutation::StaticCullPermutation;

/// View a shadow cull fills: a sun cascade, a light face kept while its casters are unchanged, the top-down water map,
/// or the movable rows drawn into a sun cascade each frame. All but the last skip movable rows. A level's sun cascades
/// are culled together instead (`StaticCullPass::record_cascades`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ShadowCull {
  Cascade,
  LightFace,
  Water,
  Movable,
}

impl ShadowCull {
  /// Number of kinds, one pipeline each.
  pub(crate) const COUNT: usize = 4;

  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// The cull's variant its pipelines are built with.
  pub(crate) const fn get_permutation(self) -> StaticCullPermutation {
    StaticCullPermutation {
      is_shadow: true,
      is_finest: matches!(self, Self::LightFace),
      is_water: matches!(self, Self::Water),
      is_movable: matches!(self, Self::Movable),
    }
  }
}
