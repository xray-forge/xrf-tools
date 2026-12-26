use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch};

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::ray::slab_ray::SlabRay;
use crate::tracer::bvh::bvh_packet_visit::BvhPacketVisit;
use crate::tracer::bvh::bvh_tracer::BvhTracer;
use crate::tracer::bvh::bvh4_block::Bvh4Block;
use crate::tracer::bvh::bvh8_child::Bvh8Child;
use crate::tracer::bvh::bvh8_node::Bvh8Node;
use crate::tracer::trace_hit::TraceHit;

impl BvhTracer {
  /// Traces one packet of at most [`Self::PACKET_RAYS`] rays: each node is visited once for the packet, and its boxes
  /// are tested for each ray still active in it.
  pub(super) fn trace_packet(&self, rays: &[Ray], visit: impl FnMut(usize, TraceHit)) {
    debug_assert!(
      rays.len() <= Self::PACKET_RAYS,
      "a packet holds at most {} rays",
      Self::PACKET_RAYS
    );

    if !self.nodes.is_empty() && !rays.is_empty() {
      dispatch!(Level::new(), simd => self.walk_packet(simd, rays, visit));
    }
  }

  /// Walks as [`Self::trace_packet`] on the processor's vectors.
  #[inline(always)]
  fn walk_packet<S: Simd>(&self, simd: S, rays: &[Ray], mut visit: impl FnMut(usize, TraceHit)) {
    let slabs: Vec<SlabRay> = rays.iter().map(|ray| SlabRay::new(ray.origin, ray.direction)).collect();
    let mut full: [u64; Self::MASK_WORDS] = [0; Self::MASK_WORDS];

    for index in 0..rays.len() {
      full[index / 64] |= 1 << (index % 64);
    }

    let mut stack: Vec<BvhPacketVisit> = vec![BvhPacketVisit {
      child: Bvh8Child::ROOT,
      mask: full,
    }];

    while let Some(packet) = stack.pop() {
      if packet.child.is_leaf() {
        let blocks: &[Bvh4Block] = &self.blocks[packet.child.get_blocks()];

        for index in packet.iter_rays() {
          for block in blocks {
            let Some(mut crossings) = block.cross(simd, &rays[index], Facing::Front) else {
              continue;
            };

            while let Some(hit) = crossings.pop() {
              visit(index, hit);
            }
          }
        }

        continue;
      }

      let node: &Bvh8Node = &self.nodes[packet.child.get_place()];
      let mut masks: [[u64; Self::MASK_WORDS]; Bvh8Node::WIDTH] = [[0; Self::MASK_WORDS]; Bvh8Node::WIDTH];
      let mut left: u8 = 0;

      for index in packet.iter_rays() {
        let reached: u8 = slabs[index].get_entries(simd, &node.planes, rays[index].range).reached & node.held;

        left |= reached;

        for (slot, mask) in masks.iter_mut().enumerate() {
          mask[index / 64] |= u64::from((reached >> slot) & 1) << (index % 64);
        }
      }

      // Pushes the last child first, so that the first is walked next.
      while left != 0 {
        let slot: usize = left.ilog2() as usize;

        left ^= 1 << slot;
        stack.push(BvhPacketVisit {
          child: node.children[slot],
          mask: masks[slot],
        });
      }
    }
  }
}
