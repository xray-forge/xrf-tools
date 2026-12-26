use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;

/// A slot put by an item's writer: its index and its run of clusters, both counted from the item's first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticWrittenSlot {
  pub slot: u32,
  pub clusters: StaticClusterRun,
}
