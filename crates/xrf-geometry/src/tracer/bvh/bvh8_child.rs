use std::ops::Range;

/// What lies in one box of a [`super::bvh8_node::Bvh8Node`]: a node below by its place, or a leaf by its first block
/// and whether a second follows, in one number so that a walk's stack stays small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Bvh8Child(u32);

impl Bvh8Child {
  /// The tree's first node.
  pub(crate) const ROOT: Self = Self(0);

  /// Set for a leaf, and for a leaf of two blocks. A tree's places stay below both, as it has no more nodes or blocks
  /// than faces, which a tracer holds to [`Self::PLACES`].
  const LEAF: u32 = 1 << 31;
  const PAIR: u32 = 1 << 30;

  /// The places a child names, nodes and blocks alike.
  pub(crate) const PLACES: usize = 1 << 30;

  pub(crate) fn node(place: usize) -> Self {
    Self(place as u32)
  }

  /// The leaf whose blocks start at `first`, two of them where `is_pair`.
  pub(crate) fn leaf(first: usize, is_pair: bool) -> Self {
    Self(first as u32 | Self::LEAF | if is_pair { Self::PAIR } else { 0 })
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

  /// A node's place among the tree's nodes.
  pub(crate) fn get_place(self) -> usize {
    (self.0 & !(Self::LEAF | Self::PAIR)) as usize
  }

  /// A leaf's blocks among the tree's blocks.
  pub(crate) fn get_blocks(self) -> Range<usize> {
    let first: usize = self.get_place();

    first..first + 1 + usize::from(self.0 & Self::PAIR != 0)
  }
}
