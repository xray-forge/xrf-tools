use xrf_error::XrfResult;

use crate::bits::{BitReader, BitWriter};
use crate::lzhuf_constants::{LEAF_COUNT, NODE_COUNT, REBUILD_FREQUENCY_LIMIT};
use crate::tree::TreeEntry;

/// The adaptive Huffman tree both sides of the codec keep in lockstep.
///
/// Nodes are held in one order of descending frequency, so a node is promoted by swapping it with the first node as
/// frequent as it, rather than by relinking pointers. Decoding a value and coding one both end in the same frequency
/// update, which is what keeps the encoder's tree and the decoder's tree identical without either side transmitting the
/// tree.
///
/// Every index comes from the tree itself, which no stream can bend. The arrays' lengths are powers of two and an index
/// wraps at them, so reading one needs no check.
#[derive(Clone)]
pub(crate) struct DynamicHuffmanTree {
  /// What each node holds.
  entries: [TreeEntry; Self::SLOT_COUNT],
  frequencies: [u16; Self::SLOT_COUNT],
  /// The node holding each entry, by [`TreeEntry::get_number`]: a value's leaf, or a pair of children's parent.
  links: [u16; TreeEntry::LIMIT],
  /// The first node of each frequency a node has; what it holds for any other frequency is left over and not read.
  leaders: Box<[u16; Self::LEADER_COUNT]>,
}

impl DynamicHuffmanTree {
  /// Room for every node, a power of two.
  const SLOT_COUNT: usize = NODE_COUNT.next_power_of_two();

  /// Room for every frequency up to the one that forces a rebuild, a power of two.
  const LEADER_COUNT: usize = (REBUILD_FREQUENCY_LIMIT as usize + 1).next_power_of_two();

  /// Build the balanced starting tree, where every value has frequency 1.
  ///
  /// Both sides start from this exact shape; it is never transmitted.
  pub(crate) fn new() -> Self {
    let mut tree: Self = Self {
      entries: [TreeEntry::leaf(0); Self::SLOT_COUNT],
      frequencies: [0; Self::SLOT_COUNT],
      links: [0; TreeEntry::LIMIT],
      leaders: Box::new([0; Self::LEADER_COUNT]),
    };

    // Leaves occupy the tail in descending value order.
    for value in 0..LEAF_COUNT {
      tree.place(NODE_COUNT - 1 - value, TreeEntry::leaf(value as u16), 1);
    }

    // Every node before them is the parent of the next pair up from the tail.
    for index in (0..NODE_COUNT - LEAF_COUNT).rev() {
      let higher: usize = index * 2 + 2;

      tree.place(
        index,
        TreeEntry::branch_over(higher),
        tree.frequencies[higher - 1] + tree.frequencies[higher],
      );
    }

    tree.find_leaders();

    tree
  }

  /// Walk from the root to a leaf, one stream bit per branch, and account for the value read.
  ///
  /// Every bit sequence walks to a leaf, so only a stream that runs out fails: the tree's shape never depends on what
  /// the stream holds.
  #[inline]
  pub(crate) fn read_code(&mut self, reader: &mut BitReader<'_>) -> XrfResult<u16> {
    let mut bits: u64 = reader.peek();
    let mut length: u32 = 0;
    let mut entry: TreeEntry = self.entries[0];

    while !entry.is_leaf() {
      // A one bit steps to the lower child.
      let child: usize = entry.get_higher_child() - (bits >> (u64::BITS - 1)) as usize;

      entry = self.entries[child % Self::SLOT_COUNT];
      bits <<= 1;
      length += 1;
    }

    // Frequencies at least add up from one level to the next like Fibonacci numbers, so no path under a root of at most
    // `REBUILD_FREQUENCY_LIMIT` is longer than about twenty.
    debug_assert!(length <= BitReader::PEEK_BITS, "a code fits what was peeked");

    reader.consume(length)?;

    let value: u16 = entry.get_value();

    self.count(value);

    Ok(value)
  }

  /// Write the path from the root down to `value`'s leaf, then account for the value written.
  ///
  /// The exact mirror of [`Self::read_code`]: the walk collects bits from the leaf upward, so they are
  /// emitted in reverse to put the root's bit first, and the frequency update happens after coding on
  /// both sides. That ordering is what keeps the two trees identical step for step.
  #[inline]
  pub(crate) fn write_code(&mut self, value: u16, writer: &mut BitWriter) {
    let mut index: usize = self.get_node_of(TreeEntry::leaf(value));
    let mut code: u32 = 0;
    let mut length: u32 = 0;

    while index != 0 {
      // Children pair as an odd lower and an even higher index, so a node's own index is its bit, as `EncodeChar`
      // takes it.
      code |= ((index & 1) as u32) << length;
      length += 1;
      index = self.get_node_of(TreeEntry::branch_over(index));
    }

    writer.write_bits(code, length);
    self.count(value);
  }

  /// Account for one occurrence of `value`, re-ordering the tree so frequencies stay descending.
  #[inline]
  fn count(&mut self, value: u16) {
    if self.frequencies[0] >= REBUILD_FREQUENCY_LIMIT {
      self.rebuild();
    }

    self.frequencies[0] += 1;

    let mut index: usize = self.get_node_of(TreeEntry::leaf(value));

    while index != 0 {
      let frequency: u16 = self.frequencies[index % Self::SLOT_COUNT];
      let leader: usize = usize::from(self.leaders[usize::from(frequency) % Self::LEADER_COUNT]);

      debug_assert!(leader > 0 && leader <= index, "a frequency leads at its first node");

      // Near the root no two nodes are as frequent, so this is foretold and the next parent read before the leader is.
      if leader == index {
        self.advance(index, frequency);
        index = self.get_node_of(TreeEntry::branch_over(index));
      } else {
        self.swap(index, leader);
        self.advance(leader, frequency);
        index = self.get_node_of(TreeEntry::branch_over(leader));
      }
    }
  }

  /// Exchange what two nodes hold, their frequencies being the same.
  #[inline]
  fn swap(&mut self, first: usize, second: usize) {
    let entry: TreeEntry = self.entries[first % Self::SLOT_COUNT];
    let other: TreeEntry = self.entries[second % Self::SLOT_COUNT];

    self.entries[first % Self::SLOT_COUNT] = other;
    self.entries[second % Self::SLOT_COUNT] = entry;
    self.links[other.get_number() % TreeEntry::LIMIT] = first as u16;
    self.links[entry.get_number() % TreeEntry::LIMIT] = second as u16;
  }

  /// Add one to the frequency of the first node of `frequency`, which keeps the order.
  ///
  /// Never the root: a child is always rarer than its parent, so there is a node before it.
  #[inline]
  fn advance(&mut self, index: usize, frequency: u16) {
    let raised: u16 = frequency + 1;

    self.frequencies[index % Self::SLOT_COUNT] = raised;
    // The node after it leads its old frequency, where that one has it at all.
    self.leaders[usize::from(frequency) % Self::LEADER_COUNT] = index as u16 + 1;

    if self.frequencies[(index - 1) % Self::SLOT_COUNT] != raised {
      self.leaders[usize::from(raised) % Self::LEADER_COUNT] = index as u16;
    }
  }

  #[inline]
  fn get_node_of(&self, entry: TreeEntry) -> usize {
    usize::from(self.links[entry.get_number() % TreeEntry::LIMIT])
  }

  /// Halve every frequency and rebuild the tree bottom-up once the root frequency saturates, as `reconst` does.
  ///
  /// Both sides rebuild at the same point from the same state, so the rebuilt trees match. Frequencies
  /// round up while halving, which keeps every leaf non-zero and so keeps every value codable.
  #[cold]
  fn rebuild(&mut self) {
    // Every leaf, in its current order and so most frequent first, which the links cannot supply.
    let mut leaves: [(TreeEntry, u16); LEAF_COUNT] = [(TreeEntry::leaf(0), 0); LEAF_COUNT];

    for (slot, (entry, frequency)) in leaves.iter_mut().zip(
      self.entries[..NODE_COUNT]
        .iter()
        .zip(&self.frequencies)
        .filter(|(entry, _)| entry.is_leaf()),
    ) {
      *slot = (*entry, frequency.div_ceil(2));
    }

    // Leaves still to place, taken least frequent first from the end of `leaves`.
    let mut remaining: usize = LEAF_COUNT;
    // Nodes from `filled` on are placed; the next pair of children to join ends at `higher`.
    let mut filled: usize = NODE_COUNT;
    let mut higher: usize = NODE_COUNT - 1;

    while higher > 1 {
      // A branch needs two children, so pull down the least frequent leaves until it has them.
      while filled >= higher {
        remaining -= 1;
        filled -= 1;
        self.place(filled, leaves[remaining].0, leaves[remaining].1);
      }

      let frequency: u16 = self.frequencies[higher] + self.frequencies[higher - 1];

      // A leaf no more frequent than the new branch sorts after it.
      while remaining > 0 && leaves[remaining - 1].1 <= frequency {
        remaining -= 1;
        filled -= 1;
        self.place(filled, leaves[remaining].0, leaves[remaining].1);
      }

      filled -= 1;
      self.place(filled, TreeEntry::branch_over(higher), frequency);
      higher -= 2;
    }

    debug_assert!(
      remaining == 0 && filled == 0,
      "the rebuild places every leaf and ends at the root"
    );

    self.find_leaders();
  }

  /// Put an entry at `index`, where whoever it belongs to will find it.
  fn place(&mut self, index: usize, entry: TreeEntry, frequency: u16) {
    self.entries[index] = entry;
    self.frequencies[index] = frequency;
    self.links[entry.get_number()] = index as u16;
  }

  /// Note the first node of every frequency, after every node was placed anew.
  fn find_leaders(&mut self) {
    for (index, frequency) in self.frequencies[..NODE_COUNT].iter().enumerate().rev() {
      self.leaders[usize::from(*frequency)] = index as u16;
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_collections::HashSet;
  use xrf_hash::Fnv1a;

  use super::DynamicHuffmanTree;
  use crate::bits::BitReader;
  use crate::lzhuf_constants::{LEAF_COUNT, NODE_COUNT, REBUILD_FREQUENCY_LIMIT};
  use crate::tree::TreeEntry;

  /// Assert every invariant the decode walk and the update rule rely on.
  fn assert_tree_is_sound(tree: &DynamicHuffmanTree) {
    let mut leaves: HashSet<u16> = HashSet::with_capacity(LEAF_COUNT);

    assert!(!tree.entries[0].is_leaf(), "root stays a branch");

    for index in 0..NODE_COUNT {
      let entry: TreeEntry = tree.entries[index];
      let frequency: u16 = tree.frequencies[index];

      assert_eq!(
        usize::from(tree.links[entry.get_number()]),
        index,
        "an entry links to its node"
      );

      if entry.is_leaf() {
        assert!(leaves.insert(entry.get_value()), "leaf values are unique");
      } else {
        let higher: usize = entry.get_higher_child();

        assert!(higher > index && higher < NODE_COUNT, "children follow their parent");
        assert_eq!(tree.frequencies[higher - 1] + tree.frequencies[higher], frequency);
      }

      if index == 0 || tree.frequencies[index - 1] != frequency {
        assert!(
          index == 0 || tree.frequencies[index - 1] > frequency,
          "frequencies descend"
        );
        // The root is never moved, so nothing asks for its leader.
        assert!(
          index == 0 || usize::from(tree.leaders[usize::from(frequency)]) == index,
          "a frequency leads at its first node"
        );
      }
    }

    assert_eq!(leaves.len(), LEAF_COUNT, "every value stays codable");
  }

  #[test]
  fn starts_sound_and_balanced() {
    assert_tree_is_sound(&DynamicHuffmanTree::new());
  }

  #[test]
  fn stays_sound_while_frequencies_skew() {
    let mut tree: DynamicHuffmanTree = DynamicHuffmanTree::new();

    for value in 0..LEAF_COUNT as u16 {
      for _ in 0..value {
        tree.count(value);
      }
    }

    assert_tree_is_sound(&tree);
  }

  #[test]
  fn stays_sound_across_a_rebuild() {
    let mut tree: DynamicHuffmanTree = DynamicHuffmanTree::new();

    // Push the root past the rebuild limit, which is the X-Ray specific behaviour worth pinning.
    for _ in 0..REBUILD_FREQUENCY_LIMIT as usize * 2 {
      tree.count(7);
    }

    assert!(tree.frequencies[0] < REBUILD_FREQUENCY_LIMIT, "rebuild reset the root");
    assert_tree_is_sound(&tree);
  }

  /// Deterministic bits, so the digest test below needs no committed fixture.
  fn pseudo_random_source(length: usize) -> Vec<u8> {
    let mut state: u32 = 0x1234_5678;

    (0..length)
      .map(|_| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);

        (state >> 24) as u8
      })
      .collect()
  }

  /// Pins the decoded symbol sequence across a rebuild, which is where X-Ray leaves standard LHA behind.
  ///
  /// Any bit pattern is a valid walk - every path ends at a leaf - so an arbitrary stream exercises the
  /// coder without needing an encoder. The digest covers more symbols than [`REBUILD_FREQUENCY_LIMIT`],
  /// so it only holds while the tree rebuilds at X-Ray's halved limit: raising the limit to the standard
  /// 32768, or disturbing the rebuild, changes it. Real archives proved this exact code path byte for
  /// byte against the previously vendored decoder before that decoder was removed.
  #[test]
  fn decodes_a_known_symbol_sequence_across_a_rebuild() {
    const CODE_COUNT: usize = 20_000;

    let source: Vec<u8> = pseudo_random_source(64 * 1024);
    let mut reader: BitReader<'_> = BitReader::new(&source);
    let mut tree: DynamicHuffmanTree = DynamicHuffmanTree::new();
    let mut symbols: Vec<u8> = Vec::with_capacity(CODE_COUNT * 2);

    assert!(
      CODE_COUNT > REBUILD_FREQUENCY_LIMIT as usize,
      "sequence spans a rebuild"
    );

    for _ in 0..CODE_COUNT {
      let value: u16 = tree.read_code(&mut reader).expect("stream long enough for every code");

      assert!((value as usize) < LEAF_COUNT);

      symbols.extend_from_slice(&value.to_le_bytes());
    }

    assert_eq!(Fnv1a::of(&symbols), 0x1ab1_ba53_a403_9569);
    assert_tree_is_sound(&tree);
  }
}
