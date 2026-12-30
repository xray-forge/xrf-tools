/// Orientation of a chart on a lightmap page; crosswise transposes its rectangle (`blit_r`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LightmapOrientation {
  Upright,
  Crosswise,
}

impl LightmapOrientation {
  /// Every orientation, in the order the packer tries them.
  pub(crate) const ALL: [Self; 2] = [Self::Upright, Self::Crosswise];
}
