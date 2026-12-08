use xrf_error::XrfResult;

use crate::bits::{BitReader, BitWriter};
use crate::lzhuf_constants::{LEAF_COUNT, NODE_COUNT, REBUILD_FREQUENCY_LIMIT};
use crate::tree::{NodeType, TreeEntry};

/// One node of the adaptive tree.
#[derive(Clone, Copy)]
struct TreeNode {
  entry: TreeEntry,
  frequency: u16,
  /// Index of this node's parent; the root parents itself.
  parent: u16,
  /// Identifier shared by the run of adjacent nodes with the same frequency.
  group: u16,
}

impl Default for TreeNode {
  fn default() -> Self {
    Self {
      entry: TreeEntry::branch(0),
      frequency: 0,
      parent: 0,
      group: 0,
    }
  }
}

impl TreeNode {
  fn new_leaf(value: u16, group: u16) -> Self {
    Self {
      entry: TreeEntry::leaf(value),
      frequency: 1,
      parent: 0,
      group,
    }
  }

  fn new_branch(child_index: u16, frequency: u16, group: u16) -> Self {
    Self {
      entry: TreeEntry::branch(child_index),
      frequency,
      parent: 0,
      group,
    }
  }
}

/// Where each coded value currently lives in the node array.
#[derive(Clone)]
struct LeafIndex([u16; LEAF_COUNT]);

impl LeafIndex {
  fn set(&mut self, value: u16, node_index: usize) {
    debug_assert!(node_index < NODE_COUNT);

    self.0[value as usize] = node_index as u16;
  }

  fn node_index_of(&self, value: u16) -> usize {
    self.0[value as usize] as usize
  }
}

/// Identifier pool for the equal-frequency runs the update rule promotes nodes within.
///
/// Every array access below is bounded by construction: there is never more than one group per node, and
/// group identifiers only ever come out of this pool. Values decoded from a stream cannot widen either
/// bound, because they are leaf values the tree itself produced.
#[derive(Clone)]
struct FrequencyGroups {
  allocated: u16,
  /// Free-list of identifiers, consumed from the front.
  pool: [u16; NODE_COUNT],
  /// First node index belonging to each group.
  leaders: [u16; NODE_COUNT],
}

impl FrequencyGroups {
  fn new() -> Self {
    let mut groups: Self = Self {
      allocated: 0,
      pool: [0; NODE_COUNT],
      // The root's group is allocated first and is never assigned a leader explicitly during
      // construction, so zero here is what puts the root's leader at node 0.
      leaders: [0; NODE_COUNT],
    };

    groups.reset();

    groups
  }

  fn reset(&mut self) {
    self.allocated = 0;

    for (slot, identifier) in self.pool.iter_mut().zip(0u16..) {
      *slot = identifier;
    }
  }

  fn allocate(&mut self) -> u16 {
    let identifier: u16 = self.pool[self.allocated as usize];

    self.allocated += 1;

    identifier
  }

  fn free(&mut self, group: u16) {
    self.allocated -= 1;
    self.pool[self.allocated as usize] = group;
  }

  fn set_leader(&mut self, group: u16, node_index: usize) {
    debug_assert!(node_index < NODE_COUNT);

    self.leaders[group as usize] = node_index as u16;
  }

  fn leader_of(&self, group: u16) -> usize {
    self.leaders[group as usize] as usize
  }

  /// Hand leadership of a group to the node after its current leader.
  fn advance_leader(&mut self, group: u16) {
    self.leaders[group as usize] += 1;
  }
}

/// The adaptive Huffman tree both sides of the codec keep in lockstep.
///
/// Nodes are held in one array ordered by descending frequency, so a node is promoted by swapping it with
/// the leader of its frequency group rather than by relinking pointers. Decoding a value and coding one
/// both end in the same frequency update, which is what keeps the encoder's tree and the decoder's tree
/// identical without either side transmitting the tree.
#[derive(Clone)]
pub(crate) struct DynamicHuffmanTree {
  nodes: [TreeNode; NODE_COUNT],
  leaf_index: LeafIndex,
  groups: FrequencyGroups,
}

impl DynamicHuffmanTree {
  /// Build the balanced starting tree, where every value has frequency 1.
  ///
  /// Both sides start from this exact shape; it is never transmitted.
  pub(crate) fn new() -> Self {
    let mut groups: FrequencyGroups = FrequencyGroups::new();
    let mut nodes: [TreeNode; NODE_COUNT] = [TreeNode::default(); NODE_COUNT];
    let leaf_index: LeafIndex = LeafIndex(std::array::from_fn(|value| (NODE_COUNT - 1 - value) as u16));

    let mut last_group: u16 = groups.allocate();

    // Leaves occupy the tail of the array in descending value order.
    for (node, value) in nodes[NODE_COUNT - LEAF_COUNT..].iter_mut().rev().zip(0u16..) {
      *node = TreeNode::new_leaf(value, last_group);
    }

    // Fold the tail pairwise into parents until only the root is left.
    let mut tail_length: usize = LEAF_COUNT;
    let mut rest: &mut [TreeNode] = &mut nodes[..];
    let mut last_frequency: u16 = 0;

    while tail_length > 1 {
      let rest_length: usize = rest.len();
      let parent_length: usize = tail_length / 2;
      let (head, children) = rest.split_at_mut(rest_length - parent_length * 2);
      let head_end: usize = head.len() - (tail_length & 1);

      for ((child_nodes, child_index), (index, parent_node)) in children
        .rchunks_exact_mut(2)
        .zip((0..rest_length).rev().step_by(2))
        .zip(head[..head_end].iter_mut().enumerate().rev())
      {
        let mut frequency: u16 = 0;

        for child in child_nodes.iter_mut() {
          frequency += child.frequency;
          child.parent = index as u16;
        }

        if frequency != last_frequency {
          groups.set_leader(last_group, index + 1);
          last_frequency = frequency;
          last_group = groups.allocate();
        }

        *parent_node = TreeNode::new_branch(child_index as u16, frequency, last_group);
      }

      tail_length -= parent_length;
      rest = head;
    }

    Self {
      nodes,
      leaf_index,
      groups,
    }
  }

  /// Walk from the root to a leaf, one stream bit per branch, and account for the value read.
  ///
  /// Every bit sequence walks to a leaf, so only a stream that runs out fails: the tree's shape never depends on what
  /// the stream holds, which is why the walk and the update below index the node array without refusing anything.
  pub(crate) fn read_code(&mut self, reader: &mut BitReader<'_>) -> XrfResult<u16> {
    let mut index: usize = 0;

    let value: u16 = loop {
      match self.nodes[index].entry.as_type() {
        NodeType::Leaf(value) => break value,
        // A branch names its higher child, and a one bit steps to the lower one.
        NodeType::Branch(child_index) => index = usize::from(child_index) - usize::from(reader.read_bit()?),
      }
    };

    self.increment_frequency_for(value);

    Ok(value)
  }

  /// Write the path from the root down to `value`'s leaf, then account for the value written.
  ///
  /// The exact mirror of [`Self::read_code`]: the walk collects bits from the leaf upward, so they are
  /// emitted in reverse to put the root's bit first, and the frequency update happens after coding on
  /// both sides. That ordering is what keeps the two trees identical step for step.
  pub(crate) fn write_code(&mut self, value: u16, writer: &mut BitWriter) -> XrfResult<()> {
    let mut node_index: usize = self.leaf_index.node_index_of(value);
    let mut code: u32 = 0;
    let mut length: u32 = 0;

    while node_index != 0 {
      // Children pair as an odd lower and an even higher index, so a node's own index is its bit, as `EncodeChar`
      // takes it.
      code |= ((node_index & 1) as u32) << length;
      length += 1;
      node_index = usize::from(self.nodes[node_index].parent);
    }

    writer.write_bits(code, length)?;
    self.increment_frequency_for(value);

    Ok(())
  }

  /// Account for one occurrence of `value`, re-ordering the tree so frequencies stay descending.
  fn increment_frequency_for(&mut self, value: u16) {
    if self.nodes[0].frequency >= REBUILD_FREQUENCY_LIMIT {
      self.rebuild();
    }

    self.nodes[0].frequency += 1;

    let mut node_index: usize = self.leaf_index.node_index_of(value);

    while node_index != 0 {
      node_index = self.promote_to_leader(node_index);
      node_index = self.bump_frequency(node_index);
    }
  }

  /// Swap a node with the first node of its frequency group, so incrementing it keeps the array ordered.
  fn promote_to_leader(&mut self, node_index: usize) -> usize {
    let leader_index: usize = self.groups.leader_of(self.nodes[node_index].group);

    debug_assert!(leader_index <= node_index, "a group leads at its first node");

    if leader_index != node_index {
      let node_entry: TreeEntry = self.nodes[node_index].entry;
      let leader_entry: TreeEntry = self.nodes[leader_index].entry;

      self.nodes[node_index].entry = leader_entry;
      self.nodes[leader_index].entry = node_entry;
      self.relink(leader_entry, node_index);
      self.relink(node_entry, leader_index);
    }

    leader_index
  }

  /// Point whatever an entry owns - a coded value or a pair of children - at the entry's new node index.
  fn relink(&mut self, entry: TreeEntry, node_index: usize) {
    match entry.as_type() {
      NodeType::Leaf(value) => self.leaf_index.set(value, node_index),
      NodeType::Branch(child_index) => {
        let higher: usize = usize::from(child_index);

        self.nodes[higher - 1].parent = node_index as u16;
        self.nodes[higher].parent = node_index as u16;
      }
    }
  }

  /// Add one to a node's frequency, moving it between frequency groups as needed, and return its parent.
  ///
  /// Never the root: a child is always rarer than its parent, so no group it leads reaches index 0.
  fn bump_frequency(&mut self, node_index: usize) -> usize {
    let previous_frequency: u16 = self.nodes[node_index - 1].frequency;
    let previous_group: u16 = self.nodes[node_index - 1].group;
    let node: &mut TreeNode = &mut self.nodes[node_index];

    node.frequency += 1;

    let frequency: u16 = node.frequency;
    let group: u16 = node.group;
    let parent: usize = usize::from(node.parent);

    // The node still shares its group with the nodes after it, so the next one takes over the group.
    if self.nodes.get(node_index + 1).is_some_and(|next| next.group == group) {
      self.groups.advance_leader(group);

      if frequency == previous_frequency {
        self.nodes[node_index].group = previous_group;
      } else {
        let allocated: u16 = self.groups.allocate();

        self.nodes[node_index].group = allocated;
        self.groups.set_leader(allocated, node_index);
      }

      return parent;
    }

    // The node was alone in its group, so that group is spent once the node joins the previous one.
    if frequency == previous_frequency {
      self.groups.free(group);
      self.nodes[node_index].group = previous_group;
    }

    parent
  }

  /// Halve every frequency and rebuild the tree bottom-up once the root frequency saturates, as `reconst` does.
  ///
  /// Both sides rebuild at the same point from the same state, so the rebuilt trees match. Frequencies
  /// round up while halving, which keeps every leaf non-zero and so keeps every value codable.
  fn rebuild(&mut self) {
    // Every leaf, in its current order and so most frequent first, which the leaf index cannot supply.
    let mut leaves: [TreeNode; LEAF_COUNT] = [TreeNode::default(); LEAF_COUNT];

    for (slot, node) in leaves
      .iter_mut()
      .zip(self.nodes.iter().filter(|node| node.entry.is_leaf()))
    {
      *slot = TreeNode {
        entry: node.entry,
        frequency: node.frequency.div_ceil(2),
        ..TreeNode::default()
      };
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
        self.place_leaf(filled, leaves[remaining]);
      }

      let frequency: u16 = self.nodes[higher].frequency + self.nodes[higher - 1].frequency;

      // A leaf no more frequent than the new branch sorts after it.
      while remaining > 0 && leaves[remaining - 1].frequency <= frequency {
        remaining -= 1;
        filled -= 1;
        self.place_leaf(filled, leaves[remaining]);
      }

      filled -= 1;
      self.nodes[filled].entry.set_as_branch(higher as u16);
      self.nodes[filled].frequency = frequency;
      self.nodes[higher - 1].parent = filled as u16;
      self.nodes[higher].parent = filled as u16;
      higher -= 2;
    }

    debug_assert!(
      remaining == 0 && filled == 0,
      "the rebuild places every leaf and ends at the root"
    );

    self.rebuild_groups();
  }

  /// Put a leaf at `index`, where its parent will find it once placed.
  fn place_leaf(&mut self, index: usize, leaf: TreeNode) {
    self.leaf_index.set(leaf.entry.as_value(), index);
    self.nodes[index].entry = leaf.entry;
    self.nodes[index].frequency = leaf.frequency;
  }

  /// Re-derive the equal-frequency runs after a rebuild has reordered every node.
  fn rebuild_groups(&mut self) {
    self.groups.reset();

    let mut group: u16 = self.groups.allocate();
    let mut frequency: u16 = self.nodes[0].frequency;

    self.nodes[0].group = group;
    self.groups.set_leader(group, 0);

    for (offset, node) in self.nodes[1..].iter_mut().enumerate() {
      if node.frequency == frequency {
        node.group = group;
      } else {
        frequency = node.frequency;
        group = self.groups.allocate();
        node.group = group;
        self.groups.set_leader(group, offset + 1);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use xrf_collections::{HashMap, HashSet};

  use super::{DynamicHuffmanTree, TreeNode};
  use crate::bits::BitReader;
  use crate::lzhuf_constants::{LEAF_COUNT, NODE_COUNT, REBUILD_FREQUENCY_LIMIT};
  use crate::tree::NodeType;

  /// Assert every invariant the decode walk and the update rule rely on.
  fn assert_tree_is_sound(tree: &DynamicHuffmanTree) {
    let mut leaves: HashMap<u16, usize> = HashMap::with_capacity(LEAF_COUNT);
    let mut children: HashSet<u16> = HashSet::with_capacity(NODE_COUNT);
    let mut groups: HashSet<u16> = HashSet::with_capacity(NODE_COUNT);
    let mut frequency: u16 = u16::MAX;
    let mut group: u16 = u16::MAX;

    assert!(!tree.nodes[0].entry.is_leaf(), "root stays a branch");

    for (index, node) in tree.nodes.iter().enumerate() {
      match node.entry.as_type() {
        NodeType::Leaf(value) => {
          assert!((value as usize) < LEAF_COUNT, "leaf value in range");
          assert!(leaves.insert(value, index).is_none(), "leaf values are unique");
        }
        NodeType::Branch(child_index) => {
          assert_ne!(child_index, 0, "no default node survives");
          assert_eq!(child_index & 1, 0, "children are paired on even indices");
          assert!(children.insert(child_index), "children have one parent");

          let lower: &TreeNode = &tree.nodes[child_index as usize - 1];
          let higher: &TreeNode = &tree.nodes[child_index as usize];

          assert_eq!(lower.parent as usize, index);
          assert_eq!(higher.parent as usize, index);
          assert_eq!(lower.frequency + higher.frequency, node.frequency);
        }
      }

      assert!(node.frequency <= frequency, "frequencies descend");

      if node.frequency == frequency {
        assert_eq!(node.group, group, "equal frequencies share a group");
      } else {
        assert_ne!(node.group, group, "a frequency change starts a group");
        assert!(groups.insert(node.group), "groups are unique");
        assert_eq!(
          tree.groups.leader_of(node.group),
          index,
          "group leads at its first node"
        );

        group = node.group;
        frequency = node.frequency;
      }
    }

    assert_eq!(leaves.len(), LEAF_COUNT, "every value stays codable");

    for (value, index) in leaves {
      assert_eq!(tree.leaf_index.node_index_of(value), index, "leaf index agrees");
    }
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
        tree.increment_frequency_for(value);
      }
    }

    assert_tree_is_sound(&tree);
  }

  #[test]
  fn stays_sound_across_a_rebuild() {
    let mut tree: DynamicHuffmanTree = DynamicHuffmanTree::new();

    // Push the root past the rebuild limit, which is the X-Ray specific behaviour worth pinning.
    for _ in 0..REBUILD_FREQUENCY_LIMIT as usize * 2 {
      tree.increment_frequency_for(7);
    }

    assert!(
      tree.nodes[0].frequency < REBUILD_FREQUENCY_LIMIT,
      "rebuild reset the root"
    );
    assert_tree_is_sound(&tree);
  }

  /// Deterministic bits, so the golden test below needs no committed fixture.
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
    let mut digest: u64 = 0xcbf2_9ce4_8422_2325;

    assert!(
      CODE_COUNT > REBUILD_FREQUENCY_LIMIT as usize,
      "sequence spans a rebuild"
    );

    for _ in 0..CODE_COUNT {
      let value: u16 = tree.read_code(&mut reader).expect("stream long enough for every code");

      assert!((value as usize) < LEAF_COUNT);

      digest = (digest ^ u64::from(value)).wrapping_mul(0x0000_0100_0000_01b3);
    }

    assert_eq!(digest, 0xf750_9dc2_6ba1_ed02);
    assert_tree_is_sound(&tree);
  }
}
