use crate::ray::ray_crossing::RayCrossing;
use crate::tracer::bvh::bvh8_leaf::Bvh8Leaf;
use crate::tracer::trace_hit::TraceHit;

/// Where a ray crosses a leaf's faces.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bvh8Crossings {
  /// The lanes of the faces crossed, a bit each from the lowest.
  pub(crate) crossed: u8,
  /// Each lane's face.
  pub(crate) faces: [u32; Bvh8Leaf::WIDTH],
  pub(crate) distances: [f32; Bvh8Leaf::WIDTH],
  pub(crate) us: [f32; Bvh8Leaf::WIDTH],
  pub(crate) vs: [f32; Bvh8Leaf::WIDTH],
}

impl Bvh8Crossings {
  /// The next face crossed and not taken yet, from the lowest lane.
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
