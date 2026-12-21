use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;

/// One slot as an item's writer put it: its index and the run of clusters it took, both counted from the item's own
/// first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticWrittenSlot {
  pub slot: u32,
  pub clusters: StaticClusterRun,
}
