/// Drawables of one surface, gathered while walking a sector.
#[derive(Debug, Default)]
pub(crate) struct SectorSectionGathering {
  pub(crate) drawables: Vec<u32>,
  /// Number of indices of each drawable, in the order of `drawables`; clusters are cut from these runs.
  pub(crate) runs: Vec<u32>,
  pub(crate) indices: Vec<u32>,
}
