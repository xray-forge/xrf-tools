use std::ops::Range;

/// The child in one box of a [`super::bvh8_node::Bvh8Node`]: the index of a node, or the first block of a leaf and
/// whether a second follows. It is one number, which keeps a walk's stack small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bvh8Child(u32);

impl Bvh8Child {
  /// The tree's first node.
  pub(crate) const ROOT: Self = Self(0);

  /// Bits set for a leaf, and for a leaf of two blocks. A tree has no more nodes or blocks than faces, which a tracer
  /// limits to [`Self::PLACES`], so an index never reaches them.
  const LEAF: u32 = 1 << 31;
  const PAIR: u32 = 1 << 30;

  /// Number of nodes or blocks a child can name.
  pub(crate) const PLACES: usize = 1 << 30;

  pub(crate) fn node(place: usize) -> Self {
    Self(place as u32)
  }

  /// Creates the leaf whose blocks start at `first`, two of them where `is_pair`.
  pub(crate) fn leaf(first: usize, is_pair: bool) -> Self {
    Self(first as u32 | Self::LEAF | if is_pair { Self::PAIR } else { 0 })
  }

  /// Returns the child as one number, for [`Self::from_bits`].
  pub(crate) fn to_bits(self) -> u32 {
    self.0
  }

  pub(crate) fn from_bits(bits: u32) -> Self {
    Self(bits)
  }

  pub(crate) fn is_leaf(self) -> bool {
    self.0 & Self::LEAF != 0
  }

  /// Returns a node's index among the tree's nodes.
  pub(crate) fn get_place(self) -> usize {
    (self.0 & !(Self::LEAF | Self::PAIR)) as usize
  }

  /// Returns a leaf's run among the tree's blocks.
  pub(crate) fn get_blocks(self) -> Range<usize> {
    let first: usize = self.get_place();

    first..first + 1 + usize::from(self.0 & Self::PAIR != 0)
  }
}
