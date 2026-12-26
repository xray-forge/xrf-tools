/// Selected part of a static scene: a place, or any, and the runs of clusters that draw it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct StaticSelection {
  /// Place of the marked clusters, or `None` for any.
  pub place: Option<u32>,
  /// Runs of clusters, each as its first and the one past its last.
  pub runs: Vec<[u32; 2]>,
}

impl StaticSelection {
  /// Run of every cluster, for a selection given by its place alone.
  pub(crate) const ANY_CLUSTER: [u32; 2] = [0, u32::MAX];
}
