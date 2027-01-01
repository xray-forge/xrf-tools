use xrf_renderer_contract::StaticSectorPlace;
use xrf_visual::VisualIndexWindow;

/// Places of one mesh, gathered while walking a sector.
#[derive(Debug)]
pub(crate) struct SectorMeshGathering {
  /// Visual of each place, in the same order.
  pub(crate) visuals: Vec<u32>,
  pub(crate) places: Vec<StaticSectorPlace>,
  /// Detail levels shared by every place, finest first.
  pub(crate) windows: Vec<VisualIndexWindow>,
}
