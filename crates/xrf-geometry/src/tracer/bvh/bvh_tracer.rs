use std::ops::ControlFlow;
use std::time::Duration;

use obvhs::BvhBuildParams;
use obvhs::bvh2::Bvh2;
use obvhs::bvh2::builder::build_bvh2_from_tris;
use xrf_math::glam::{Vec3, Vec3A};
use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch};

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::ray::slab_entries::SlabEntries;
use crate::ray::slab_ray::SlabRay;
use crate::tracer::bvh::bvh_visit::BvhVisit;
use crate::tracer::bvh::bvh4_block::Bvh4Block;
use crate::tracer::bvh::bvh8_child::Bvh8Child;
use crate::tracer::bvh::bvh8_hierarchy::Bvh8Hierarchy;
use crate::tracer::bvh::bvh8_node::Bvh8Node;
use crate::tracer::face_walk::FaceWalk;
use crate::tracer::trace_hit::TraceHit;
use crate::tracer::tracer::Tracer;
use crate::tracer::walk_stack::WalkStack;
use crate::triangle::triangle::Triangle;

/// The triangles in a bounding volume hierarchy: `obvhs`' binary PLOC build at its medium quality, collapsed to eight
/// boxes a node and walked by its own traversal, eight boxes a step. `obvhs`' own traversals take a zero direction
/// component's inverse as a large finite number and miss faces on such rays, where `SlabRay` takes it as infinite.
pub struct BvhTracer {
  /// The root first.
  pub(crate) nodes: Vec<Bvh8Node>,
  /// The faces, four a block, each leaf's in a run: the tracer's one copy of them.
  pub(crate) blocks: Vec<Bvh4Block>,
  /// Each face's place among the blocks' lanes, in the order the faces were given.
  pub(crate) slots: Vec<u32>,
}

impl BvhTracer {
  /// Rays a packet's masks hold; [`Tracer::for_each_packet_hit`] traces more as several packets.
  pub const PACKET_RAYS: usize = 256;

  /// The `u64` words of a packet's masks.
  pub(crate) const MASK_WORDS: usize = Self::PACKET_RAYS / 64;

  /// Builds the hierarchy over faces given as three indices into `vertices` each.
  ///
  /// # Panics
  ///
  /// Panics when a face names a vertex `vertices` does not hold, or as [`Self::of_triangles`] does.
  pub fn new(vertices: &[Vec3], faces: &[[u32; 3]]) -> Self {
    Self::of_triangles(
      faces
        .iter()
        .map(|face| Triangle::new(face.map(|index| vertices[index as usize])))
        .collect(),
    )
  }

  /// Builds the hierarchy over the triangles given, each face named by its index among them.
  ///
  /// # Panics
  ///
  /// Panics when the triangles are more than a tree's places name, 2³⁰.
  pub fn of_triangles(triangles: Vec<Triangle>) -> Self {
    assert!(
      triangles.len() <= Bvh8Child::PLACES,
      "a tracer names its faces' places in 30 bits, and {} triangles are more",
      triangles.len()
    );

    let shapes: Vec<obvhs::triangle::Triangle> = triangles
      .iter()
      .map(|triangle| obvhs::triangle::Triangle {
        v0: triangle.corners[0],
        v1: triangle.corners[1],
        v2: triangle.corners[2],
      })
      .collect();
    // A leaf is a run of at most two blocks, which a child names.
    let params: BvhBuildParams = BvhBuildParams {
      max_prims_per_leaf: 2 * Bvh4Block::WIDTH as u32,
      ..BvhBuildParams::medium_build()
    };
    let bvh: Bvh2 = build_bvh2_from_tris(&shapes, params, &mut Duration::default());

    let Bvh8Hierarchy { nodes, blocks } = Bvh8Node::collapse(&bvh, &triangles);
    let mut slots: Vec<u32> = vec![0; triangles.len()];

    for (place, face) in Self::iter_lanes(&blocks) {
      slots[face as usize] = place;
    }

    Self { nodes, blocks, slots }
  }

  /// Each face the blocks hold with its place among their lanes, in the blocks' order.
  pub(crate) fn iter_lanes(blocks: &[Bvh4Block]) -> impl Iterator<Item = (u32, u32)> {
    blocks.iter().zip(0u32..).flat_map(|(block, index)| {
      block
        .iter_faces()
        .zip(0u32..)
        .map(move |(face, lane)| (index * Bvh4Block::WIDTH as u32 + lane, face))
    })
  }

  /// [`FaceWalk::walk`] on the processor's vectors.
  #[inline(always)]
  fn walk_nodes<S: Simd>(&self, simd: S, ray: &Ray, facing: Facing, mut visit: impl FnMut(TraceHit, &mut f32) -> bool) {
    let slab: SlabRay = SlabRay::new(ray.origin, ray.direction);
    let mut reach: f32 = ray.range;
    let mut stack: WalkStack<BvhVisit> = WalkStack::new(BvhVisit {
      child: Bvh8Child::ROOT,
      entry: 0.0,
    });

    while let Some(BvhVisit { child, entry }) = stack.pop() {
      // A face met since may have shortened the reach.
      if entry > reach {
        continue;
      }

      if !child.is_leaf() {
        let node: &Bvh8Node = &self.nodes[child.get_place()];
        let SlabEntries { reached, distances } = slab.get_entries(simd, &node.planes, reach);
        let mut left: u8 = reached & node.held;

        // The last child first, so the first is the next one walked.
        while left != 0 {
          let slot: usize = left.ilog2() as usize;

          left ^= 1 << slot;
          stack.push(BvhVisit {
            child: node.children[slot],
            entry: distances[slot],
          });
        }

        continue;
      }

      for block in &self.blocks[child.get_blocks()] {
        let Some(mut crossings) = block.cross(simd, ray, facing) else {
          continue;
        };

        while let Some(hit) = crossings.pop() {
          if visit(hit, &mut reach) {
            return;
          }
        }
      }
    }
  }

  /// [`Tracer::for_each_face_in_box`] on the processor's vectors.
  #[inline(always)]
  fn walk_box<S: Simd>(&self, simd: S, center: Vec3, half: Vec3, mut visit: impl FnMut(u32)) {
    let (low, high) = (Vec3A::from(center - half), Vec3A::from(center + half));
    let mut stack: WalkStack<Bvh8Child> = WalkStack::new(Bvh8Child::ROOT);

    while let Some(child) = stack.pop() {
      if !child.is_leaf() {
        let node: &Bvh8Node = &self.nodes[child.get_place()];
        let mut left: u8 = node.get_overlapping(simd, low, high);

        while left != 0 {
          let slot: usize = left.ilog2() as usize;

          left ^= 1 << slot;
          stack.push(node.children[slot]);
        }
      } else {
        for (face, triangle) in self.blocks[child.get_blocks()]
          .iter()
          .flat_map(Bvh4Block::iter_triangles)
        {
          if triangle.overlaps_box(center, half) {
            visit(face);
          }
        }
      }
    }
  }
}

impl FaceWalk for BvhTracer {
  fn walk(&self, ray: &Ray, facing: Facing, visit: impl FnMut(TraceHit, &mut f32) -> bool) {
    if !self.nodes.is_empty() {
      dispatch!(Level::new(), simd => self.walk_nodes(simd, ray, facing, visit));
    }
  }
}

impl Tracer for BvhTracer {
  fn get_face_count(&self) -> usize {
    self.slots.len()
  }

  fn get_triangle(&self, face: u32) -> Triangle {
    let slot: usize = self.slots[face as usize] as usize;

    self.blocks[slot / Bvh4Block::WIDTH].get_triangle(slot % Bvh4Block::WIDTH)
  }

  fn try_for_each_hit_facing(&self, ray: &Ray, facing: Facing, visit: impl FnMut(TraceHit) -> ControlFlow<()>) {
    self.walk_hits(ray, facing, visit);
  }

  fn for_each_packet_hit(&self, rays: &[Ray], mut visit: impl FnMut(usize, TraceHit)) {
    for (packet, first) in rays.chunks(Self::PACKET_RAYS).zip((0..).step_by(Self::PACKET_RAYS)) {
      self.trace_packet(packet, |index, hit| visit(first + index, hit));
    }
  }

  fn for_each_face_in_box(&self, center: Vec3, half: Vec3, visit: impl FnMut(u32)) {
    if !self.nodes.is_empty() {
      dispatch!(Level::new(), simd => self.walk_box(simd, center, half, visit));
    }
  }

  fn get_nearest_hit(&self, ray: &Ray) -> Option<TraceHit> {
    self.walk_nearest_hit(ray)
  }

  fn is_blocked(&self, ray: &Ray) -> bool {
    self.walk_is_blocked(ray)
  }

  fn get_face_nearest_along(&self, point: Vec3, direction: Vec3, reach: f32) -> Option<u32> {
    self.walk_face_nearest_along(point, direction, reach)
  }
}
