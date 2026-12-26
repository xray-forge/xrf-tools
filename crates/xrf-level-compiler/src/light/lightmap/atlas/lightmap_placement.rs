use crate::light::lightmap::chart::lightmap_orientation::LightmapOrientation;

/// Place of a chart on a lightmap page: its rectangle as placed, borders included and transposed when crosswise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LightmapPlacement {
  /// Page index from 0; its textures are `lmap#N_1` and `lmap#N_2` with `N` one more.
  pub(crate) page: u32,
  pub(crate) x: u32,
  pub(crate) y: u32,
  pub(crate) width: u32,
  pub(crate) height: u32,
  pub(crate) orientation: LightmapOrientation,
}
