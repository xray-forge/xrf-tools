use xrf_math::EPS;
use xrf_math::glam::Vec3A;
use xrf_math::simd::prelude::*;
use xrf_math::simd::{f32x8, mask32x8};

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::tracer::bvh::bvh8_crossings::Bvh8Crossings;
use crate::triangle::triangle::Triangle;

/// A leaf's faces, at most eight, a lane each: their first corners, and the two edges from each.
#[derive(Clone, Copy, Debug)]
#[repr(C, align(64))]
pub(crate) struct Bvh8Leaf {
  corners: [[f32; Self::WIDTH]; 3],
  first_edges: [[f32; Self::WIDTH]; 3],
  second_edges: [[f32; Self::WIDTH]; 3],
  /// Each lane's face, [`Self::NO_FACE`] past the last.
  faces: [u32; Self::WIDTH],
}

impl Bvh8Leaf {
  pub(crate) const WIDTH: usize = 8;

  const NO_FACE: u32 = u32::MAX;

  /// The leaf of `faces` of `triangles`. A lane past them holds a triangle of no size, which no ray crosses.
  ///
  /// # Panics
  ///
  /// Panics on more faces than the lanes.
  pub(crate) fn new(triangles: &[Triangle], faces: &[u32]) -> Self {
    let mut leaf: Self = Self {
      corners: [[0.0; Self::WIDTH]; 3],
      first_edges: [[0.0; Self::WIDTH]; 3],
      second_edges: [[0.0; Self::WIDTH]; 3],
      faces: [Self::NO_FACE; Self::WIDTH],
    };

    leaf.faces[..faces.len()].copy_from_slice(faces);

    for (lane, face) in faces.iter().enumerate() {
      let [first, second, third] = triangles[*face as usize].corners;
      let (first_edge, second_edge): (Vec3A, Vec3A) = (second - first, third - first);

      for axis in 0..3 {
        leaf.corners[axis][lane] = first[axis];
        leaf.first_edges[axis][lane] = first_edge[axis];
        leaf.second_edges[axis][lane] = second_edge[axis];
      }
    }

    leaf
  }

  /// The leaf's faces.
  pub(crate) fn iter_faces(&self) -> impl Iterator<Item = u32> {
    self.faces.into_iter().take_while(|face| *face != Self::NO_FACE)
  }

  /// Where `ray` crosses the leaf's faces within its range, from the sides `facing` names; none where it crosses none.
  ///
  /// - What: [`Triangle::cross`] with a lane a face, the same operations in the same order, so the same bits. A lane
  ///   cannot return early, so each test makes a mask and a face is crossed where every mask is set.
  /// - Why: past the boxes, a ray's walk is these tests, and most of a leaf's faces are missed.
  /// - Gain: with the eight-wide boxes and the walk's own stack, a ray's walk takes 0.31 to 0.45 of the binary
  ///   hierarchy's time as the program ships (0.62 for packets), with the same hits (Ryzen 9 9950X3D, the `tracer`
  ///   bench). The lanes alone took a walk meeting either side to 0.73 of its time and left the others where they were.
  #[inline(always)]
  pub(crate) fn cross<S: Simd>(&self, simd: S, ray: &Ray, facing: Facing) -> Option<Bvh8Crossings> {
    let splat = |value: f32| f32x8::splat(simd, value);
    let direction: [f32x8<S>; 3] = Self::splat_vector(simd, ray.direction);
    let origin: [f32x8<S>; 3] = Self::splat_vector(simd, ray.origin);
    let corner: [f32x8<S>; 3] = Self::load(simd, &self.corners);
    let edge1: [f32x8<S>; 3] = Self::load(simd, &self.first_edges);
    let edge2: [f32x8<S>; 3] = Self::load(simd, &self.second_edges);
    let (zero, one, eps) = (splat(0.0), splat(1.0), splat(EPS));
    let pvec: [f32x8<S>; 3] = Self::cross_vectors(direction, edge2);
    let det: f32x8<S> = Self::dot(edge1, pvec);
    let tvec: [f32x8<S>; 3] = [origin[0] - corner[0], origin[1] - corner[1], origin[2] - corner[2]];
    let qvec: [f32x8<S>; 3] = Self::cross_vectors(tvec, edge1);
    let inverse: f32x8<S> = one / det;
    let (u, v) = (Self::dot(tvec, pvec), Self::dot(direction, qvec));
    let (is_crossed, u, v): (mask32x8<S>, f32x8<S>, f32x8<S>) = match facing {
      Facing::Front => {
        let is_missed: mask32x8<S> = det.simd_lt(eps) | v.simd_lt(zero) | (u + v).simd_gt(det);

        (!is_missed & u.simd_ge(zero) & u.simd_le(det), u * inverse, v * inverse)
      }
      Facing::Both => {
        let (u, v) = (u * inverse, v * inverse);
        let is_missed: mask32x8<S> = (det.simd_gt(-eps) & det.simd_lt(eps)) | v.simd_lt(zero) | (u + v).simd_gt(one);

        (!is_missed & u.simd_ge(zero) & u.simd_le(one), u, v)
      }
    };
    let distance: f32x8<S> = Self::dot(edge2, qvec) * inverse;
    let is_crossed: mask32x8<S> = is_crossed & distance.simd_gt(zero) & distance.simd_le(splat(ray.range));
    let crossed: u8 = is_crossed.to_bitmask() as u8;

    (crossed != 0).then(|| {
      let store = |lanes: f32x8<S>| {
        let mut values: [f32; Self::WIDTH] = [0.0; Self::WIDTH];

        lanes.store_slice(&mut values);
        values
      };

      Bvh8Crossings {
        crossed,
        faces: self.faces,
        distances: store(distance),
        us: store(u),
        vs: store(v),
      }
    })
  }

  /// `vector` in every lane. Each array here is written out: `array::map` may stay a call in a program built for size,
  /// its vectors passed through memory.
  #[inline(always)]
  fn splat_vector<S: Simd>(simd: S, vector: Vec3A) -> [f32x8<S>; 3] {
    [
      f32x8::splat(simd, vector.x),
      f32x8::splat(simd, vector.y),
      f32x8::splat(simd, vector.z),
    ]
  }

  #[inline(always)]
  fn load<S: Simd>(simd: S, lanes: &[[f32; Self::WIDTH]; 3]) -> [f32x8<S>; 3] {
    [
      f32x8::from_slice(simd, &lanes[0]),
      f32x8::from_slice(simd, &lanes[1]),
      f32x8::from_slice(simd, &lanes[2]),
    ]
  }

  /// `a x b`, each product rounded, then the difference, as [`Triangle::cross`] takes it.
  #[inline(always)]
  fn cross_vectors<S: Simd>(a: [f32x8<S>; 3], b: [f32x8<S>; 3]) -> [f32x8<S>; 3] {
    [
      a[1] * b[2] - b[1] * a[2],
      a[2] * b[0] - b[2] * a[0],
      a[0] * b[1] - b[0] * a[1],
    ]
  }

  #[inline(always)]
  fn dot<S: Simd>(a: [f32x8<S>; 3], b: [f32x8<S>; 3]) -> f32x8<S> {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
  }
}
