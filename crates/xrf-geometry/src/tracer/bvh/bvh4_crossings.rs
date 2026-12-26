use crate::ray::ray_crossing::RayCrossing;
use crate::tracer::bvh::bvh4_block::Bvh4Block;
use crate::tracer::trace_hit::TraceHit;

/// A ray's crossings of a block's faces.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bvh4Crossings {
  /// Lanes of the crossed faces not yet taken, one bit each from the lowest.
  pub(crate) crossed: u8,
  /// Each lane's face.
  pub(crate) faces: [u32; Bvh4Block::WIDTH],
  pub(crate) distances: [f32; Bvh4Block::WIDTH],
  pub(crate) us: [f32; Bvh4Block::WIDTH],
  pub(crate) vs: [f32; Bvh4Block::WIDTH],
}

impl Bvh4Crossings {
  /// Takes the next crossed face, from the lowest lane.
  pub(crate) fn pop(&mut self) -> Option<TraceHit> {
    if self.crossed == 0 {
      return None;
    }

    let lane: usize = self.crossed.trailing_zeros() as usize;

    self.crossed &= self.crossed - 1;

    Some(TraceHit::new(
      self.faces[lane],
      RayCrossing {
        distance: self.distances[lane],
        u: self.us[lane],
        v: self.vs[lane],
      },
    ))
  }
}
