/// Visuals of one surface, gathered while walking a sector.
#[derive(Debug, Default)]
pub(crate) struct SectorSectionGathering {
  pub(crate) indices: Vec<u32>,
  /// Number of indices of each visual, in order. Clusters are cut from these runs, so none spans two visuals.
  pub(crate) runs: Vec<u32>,
}
