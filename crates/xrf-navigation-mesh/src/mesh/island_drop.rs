/// Way from one island of a mesh down to another.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct IslandDrop {
  pub(crate) from: u32,
  pub(crate) to: u32,
}
