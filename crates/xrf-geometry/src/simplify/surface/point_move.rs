/// A move of one point onto a neighbour: the lost point and the kept one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PointMove {
  pub(crate) lost: u32,
  pub(crate) kept: u32,
}
