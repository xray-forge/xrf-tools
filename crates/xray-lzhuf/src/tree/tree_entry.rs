use crate::lzhuf_constants::LEAF_COUNT;

/// Entry of a tree node, a coded value or a pair of children, as one number that also indexes the tree's links.
///
/// Children sit side by side, pair `p` at the odd index `2p - 1` and the even index after it, so a branch stores only
/// the pair's number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(transparent)]
pub(crate) struct TreeEntry(u16);

impl TreeEntry {
  /// Upper bound of every entry's number, a power of two.
  pub(crate) const LIMIT: usize = 1024;

  /// Number of the leaf of value 0; pairs are numbered below it, from 1.
  const LEAF_BASE: u16 = {
    assert!(
      LEAF_COUNT < 512 && 512 + LEAF_COUNT <= Self::LIMIT,
      "pairs and leaves are told apart"
    );

    512
  };

  #[inline]
  pub(crate) fn leaf(value: u16) -> Self {
    debug_assert!(usize::from(value) < LEAF_COUNT, "a leaf holds a code");

    Self(Self::LEAF_BASE + value)
  }

  /// Returns the branch over the pair that includes the node at `child_index`.
  #[inline]
  pub(crate) fn branch_over(child_index: usize) -> Self {
    Self(child_index.div_ceil(2) as u16)
  }

  #[inline]
  pub(crate) fn is_leaf(self) -> bool {
    self.0 >= Self::LEAF_BASE
  }

  /// Returns the value of a leaf.
  #[inline]
  pub(crate) fn get_value(self) -> u16 {
    debug_assert!(self.is_leaf(), "a branch holds no value");

    self.0 - Self::LEAF_BASE
  }

  /// Returns the index of a branch's higher child, which a 0 bit leads to; a 1 bit leads to the index before it.
  #[inline]
  pub(crate) fn get_higher_child(self) -> usize {
    usize::from(self.0) * 2
  }

  #[inline]
  pub(crate) fn get_number(self) -> usize {
    usize::from(self.0)
  }
}

#[cfg(test)]
mod tests {
  use crate::lzhuf_constants::{LEAF_COUNT, NODE_COUNT};
  use crate::tree::TreeEntry;

  #[test]
  fn leaves_and_branches_never_share_a_number() {
    for value in 0..LEAF_COUNT as u16 {
      assert!(TreeEntry::leaf(value).is_leaf());
      assert_eq!(TreeEntry::leaf(value).get_value(), value);
      assert!(TreeEntry::leaf(value).get_number() < TreeEntry::LIMIT);
    }

    for child in 1..NODE_COUNT {
      assert!(!TreeEntry::branch_over(child).is_leaf());
    }
  }

  #[test]
  fn both_children_name_the_same_branch() {
    for higher in (2..NODE_COUNT).step_by(2) {
      assert_eq!(TreeEntry::branch_over(higher), TreeEntry::branch_over(higher - 1));
      assert_eq!(TreeEntry::branch_over(higher).get_higher_child(), higher);
    }
  }
}
