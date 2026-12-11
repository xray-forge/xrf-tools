/// A point moved onto a neighbour: the one lost, and the one kept.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PointMove {
  pub(crate) lost: u32,
  pub(crate) kept: u32,
}
