use crate::scene::static_scene::surface::static_surface::StaticSurface;

/// Pass that draws only the translucent surfaces taking part in it, from its own draw lists filled by the cull.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum StaticSurfacePass {
  /// Refractive glass.
  Glass,
  /// Special pass of distorting surfaces, into the distortion target.
  Distortion,
}

impl StaticSurfacePass {
  pub(crate) const ALL: [Self; 2] = [Self::Glass, Self::Distortion];

  /// Number of passes; every layout has a draw list for each.
  pub(crate) const COUNT: usize = Self::ALL.len();

  pub(crate) const fn get_index(self) -> usize {
    match self {
      Self::Glass => 0,
      Self::Distortion => 1,
    }
  }

  /// Returns the passes a surface's flags put it in, one bit each by index.
  pub(crate) fn mask_of(flags: u32) -> u32 {
    Self::ALL
      .into_iter()
      .filter(|pass| flags & pass.get_surface_flag() != 0)
      .fold(0, |mask, pass| mask | (1 << pass.get_index()))
  }

  /// Returns the surface flag that puts a surface into the pass.
  const fn get_surface_flag(self) -> u32 {
    match self {
      Self::Glass => StaticSurface::IS_GLASS,
      Self::Distortion => StaticSurface::IS_DISTORTING,
    }
  }
}
