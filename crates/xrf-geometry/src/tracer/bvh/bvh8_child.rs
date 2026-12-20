/// What lies in one box of a [`super::bvh8_node::Bvh8Node`]: a leaf or a node below, by its place in the tree, in one
/// number so that a walk's stack stays small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bvh8Child(u32);

impl Bvh8Child {
  /// The tree's first node.
  pub(crate) const ROOT: Self = Self(0);

  /// Set for a leaf. A tree's places stay below it, as it has no more nodes or leaves than faces, 2³¹ at most.
  const LEAF: u32 = 1 << 31;

  pub(crate) fn node(place: usize) -> Self {
    Self(place as u32)
  }

  pub(crate) fn leaf(place: usize) -> Self {
    Self(place as u32 | Self::LEAF)
  }

  /// The child as one number, as [`Self::from_bits`] takes it back.
  pub(crate) fn to_bits(self) -> u32 {
    self.0
  }

  pub(crate) fn from_bits(bits: u32) -> Self {
    Self(bits)
  }

  pub(crate) fn is_leaf(self) -> bool {
    self.0 & Self::LEAF != 0
  }

  /// Its place among the tree's leaves or nodes.
  pub(crate) fn get_place(self) -> usize {
    (self.0 & !Self::LEAF) as usize
  }
}
