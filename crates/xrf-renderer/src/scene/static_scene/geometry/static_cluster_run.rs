/// Run of consecutive clusters: its first and its count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct StaticClusterRun {
  pub first: u32,
  pub count: u32,
}
