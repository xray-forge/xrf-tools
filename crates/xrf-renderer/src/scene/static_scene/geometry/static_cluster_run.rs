/// A run of clusters in the order they were put: its first and how many.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct StaticClusterRun {
  pub first: u32,
  pub count: u32,
}
