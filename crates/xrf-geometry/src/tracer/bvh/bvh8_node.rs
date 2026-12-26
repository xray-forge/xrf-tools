use std::ops::Range;

use obvhs::aabb::Aabb;
use obvhs::bvh2::Bvh2;
use obvhs::bvh2::node::Bvh2Node;
use xrf_job::parallel::prelude::*;
use xrf_math::glam::Vec3A;
use xrf_math::simd::f32x8;
use xrf_math::simd::prelude::*;

use crate::tracer::bvh::bvh4_block::Bvh4Block;
use crate::tracer::bvh::bvh8_child::Bvh8Child;
use crate::tracer::bvh::bvh8_hierarchy::Bvh8Hierarchy;
use crate::tracer::bvh::bvh8_pending::Bvh8Pending;
use crate::triangle::triangle::Triangle;

/// A node with the boxes of up to eight children, a lane each, so that one step tests them all.
#[derive(Clone, Copy, Debug)]
#[repr(C, align(64))]
pub(crate) struct Bvh8Node {
  /// Low and high planes of the children's boxes across each axis.
  pub(crate) planes: [[[f32; Self::WIDTH]; 2]; 3],
  pub(crate) children: [Bvh8Child; Self::WIDTH],
  /// Slots with a child, one bit each from the lowest.
  pub(crate) held: u8,
}

impl Bvh8Node {
  pub(crate) const WIDTH: usize = 8;

  const EMPTY: Self = Self {
    planes: [[[0.0; Self::WIDTH]; 2]; 3],
    children: [Bvh8Child::ROOT; Self::WIDTH],
    held: 0,
  };

  /// Collapses the binary hierarchy `bvh` over `triangles` into nodes of eight boxes and their leaves. Each node takes
  /// its binary node's children and opens the largest into its own two, in place, until it holds eight or only leaves
  /// are left.
  ///
  /// The leaves keep their order, and a ray that reaches a box reaches every box around it. A walk therefore visits the
  /// same faces as a walk of the binary hierarchy, in the same order.
  pub(crate) fn collapse(bvh: &Bvh2, triangles: &[Triangle]) -> Bvh8Hierarchy {
    let nodes: &[Bvh2Node] = &bvh.nodes;
    let mut wide: Vec<Self> = Vec::new();
    // Run of the binary hierarchy's faces for each leaf.
    let mut runs: Vec<Range<usize>> = Vec::new();
    let mut block_count: usize = 0;

    if nodes.is_empty() {
      return Bvh8Hierarchy {
        nodes: wide,
        blocks: Vec::new(),
      };
    }

    wide.push(Self::EMPTY);

    let mut pending: Vec<Bvh8Pending> = vec![Bvh8Pending { binary: 0, place: 0 }];
    let mut children: Vec<u32> = Vec::with_capacity(Self::WIDTH);

    while let Some(Bvh8Pending { binary, place }) = pending.pop() {
      Self::select_children(nodes, binary, &mut children);

      for (slot, child) in children.iter().enumerate() {
        let node: &Bvh2Node = &nodes[*child as usize];
        let held: Bvh8Child = if node.is_leaf() {
          let (start, count): (usize, usize) = (node.first_index as usize, node.prim_count as usize);
          let held: Bvh8Child = Bvh8Child::leaf(block_count, count > Bvh4Block::WIDTH);

          runs.push(start..start + count);
          block_count += count.div_ceil(Bvh4Block::WIDTH);

          held
        } else {
          pending.push(Bvh8Pending {
            binary: *child,
            place: wide.len(),
          });
          wide.push(Self::EMPTY);

          Bvh8Child::node(wide.len() - 1)
        };

        wide[place].set(slot, &node.aabb, held);
      }
    }

    let blocks: Vec<Bvh4Block> = runs
      .into_par_iter()
      .flat_map_iter(|run| {
        bvh.primitive_indices[run]
          .chunks(Bvh4Block::WIDTH)
          .map(|faces| Bvh4Block::new(faces, |face| triangles[face as usize]))
      })
      .collect();

    Bvh8Hierarchy { nodes: wide, blocks }
  }

  /// Fills `children` with the binary nodes that become the children of `root`, or with `root` alone where it is a
  /// leaf.
  fn select_children(nodes: &[Bvh2Node], root: u32, children: &mut Vec<u32>) {
    children.clear();
    children.push(root);

    while children.len() < Self::WIDTH {
      let largest: Option<usize> = (0..children.len())
        .filter(|slot| !nodes[children[*slot] as usize].is_leaf())
        .max_by(|one, other| {
          let area = |slot: usize| nodes[children[slot] as usize].aabb.half_area();

          area(*one).total_cmp(&area(*other))
        });
      let Some(largest) = largest else {
        break;
      };
      let first: u32 = nodes[children[largest] as usize].first_index;

      children[largest] = first;
      children.insert(largest + 1, first + 1);
    }
  }

  /// Puts `child`, with its box `bounds`, in `slot`.
  fn set(&mut self, slot: usize, bounds: &Aabb, child: Bvh8Child) {
    for (axis, [low, high]) in self.planes.iter_mut().enumerate() {
      low[slot] = bounds.min[axis];
      high[slot] = bounds.max[axis];
    }

    self.children[slot] = child;
    self.held |= 1 << slot;
  }

  /// Returns the children whose boxes touch the box from `low` to `high`, one bit each from the lowest.
  #[inline(always)]
  pub(crate) fn get_overlapping<S: Simd>(&self, simd: S, low: Vec3A, high: Vec3A) -> u8 {
    let mut overlapping: u64 = u64::from(self.held);

    for (axis, [lows, highs]) in self.planes.iter().enumerate() {
      let is_beyond = f32x8::from_slice(simd, lows).simd_gt(f32x8::splat(simd, high[axis]))
        | f32x8::from_slice(simd, highs).simd_lt(f32x8::splat(simd, low[axis]));

      overlapping &= !is_beyond.to_bitmask();
    }

    overlapping as u8
  }
}
