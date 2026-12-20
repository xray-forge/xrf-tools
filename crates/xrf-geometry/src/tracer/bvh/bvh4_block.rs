use xrf_math::EPS;
use xrf_math::glam::Vec3A;
use xrf_math::simd::prelude::*;
use xrf_math::simd::{f32x4, mask32x4};

use crate::ray::facing::Facing;
use crate::ray::ray::Ray;
use crate::tracer::bvh::bvh4_crossings::Bvh4Crossings;
use crate::triangle::triangle::Triangle;

/// Four of a leaf's faces, a lane each: their three corners as given, so the block is the faces themselves and the
/// tracer keeps no other copy. A leaf is a run of one or two blocks.
///
/// - What: the corners, not a corner and two edges; [`Self::cross`] takes each edge by the subtraction
///   [`Triangle::cross`] takes it by, so the same bits.
/// - Why: a leaf held 4.1 faces of eight lanes on average (Zaton), and the edges left the triangles needing a copy of
///   their own; eight lanes of a corner and two edges, beside that copy, were 0.88 of the tracer's memory.
/// - Gain: Zaton's tracer holds 0.52 of the memory it did (171 MB), lanes 0.75 full, and its queries read less of it:
///   400,000 rays over its 2.3 million faces (M3 Pro) take 0.92 to 0.94 of the time, box queries 0.74. Where the faces
///   stay in cache, as in the `tracer` bench's 56,000, a ray takes 1.05 to 1.1 times as long and a box query 1.17, as
///   each block takes its edges again and a leaf of more than four faces is two blocks.
#[derive(Clone, Copy, Debug)]
#[repr(C, align(16))]
pub(crate) struct Bvh4Block {
  /// Each corner's axes, a lane each.
  corners: [[[f32; Self::WIDTH]; 3]; 3],
  /// Each lane's face, [`Self::NO_FACE`] past the last.
  faces: [u32; Self::WIDTH],
}

impl Bvh4Block {
  pub(crate) const WIDTH: usize = 4;

  /// A lane holding no face, which keeps a triangle of no size, crossed by no ray.
  pub(crate) const NO_FACE: u32 = u32::MAX;

  /// The block of `faces`, each a triangle `triangle` gives.
  ///
  /// # Panics
  ///
  /// Panics on more faces than the lanes.
  pub(crate) fn new(faces: &[u32], triangle: impl Fn(u32) -> Triangle) -> Self {
    let mut block: Self = Self::of_faces(faces);

    for (lane, face) in faces.iter().enumerate() {
      block.set_triangle(lane, &triangle(*face));
    }

    block
  }

  /// The block naming `faces`, each lane's triangle of no size until [`Self::set_triangle`] gives it one.
  ///
  /// # Panics
  ///
  /// Panics on more faces than the lanes.
  pub(crate) fn of_faces(faces: &[u32]) -> Self {
    let mut block: Self = Self {
      corners: [[[0.0; Self::WIDTH]; 3]; 3],
      faces: [Self::NO_FACE; Self::WIDTH],
    };

    block.faces[..faces.len()].copy_from_slice(faces);
    block
  }

  /// Puts `triangle` in `lane`.
  pub(crate) fn set_triangle(&mut self, lane: usize, triangle: &Triangle) {
    for (corner, point) in triangle.corners.iter().enumerate() {
      for axis in 0..3 {
        self.corners[corner][axis][lane] = point[axis];
      }
    }
  }

  /// The block's faces, from its first lane.
  pub(crate) fn iter_faces(&self) -> impl Iterator<Item = u32> {
    self.faces.into_iter().take_while(|face| *face != Self::NO_FACE)
  }

  /// The block's faces with their triangles, from its first lane.
  pub(crate) fn iter_triangles(&self) -> impl Iterator<Item = (u32, Triangle)> {
    self
      .iter_faces()
      .enumerate()
      .map(|(lane, face)| (face, self.get_triangle(lane)))
  }

  /// The triangle in `lane`, as it was given.
  pub(crate) fn get_triangle(&self, lane: usize) -> Triangle {
    let [first, second, third] = &self.corners;

    Triangle {
      corners: [
        Vec3A::new(first[0][lane], first[1][lane], first[2][lane]),
        Vec3A::new(second[0][lane], second[1][lane], second[2][lane]),
        Vec3A::new(third[0][lane], third[1][lane], third[2][lane]),
      ],
    }
  }

  /// Where `ray` crosses the block's faces within its range, from the sides `facing` names; none where it crosses none.
  ///
  /// - What: [`Triangle::cross`] with a lane a face, the same operations in the same order, so the same bits. A lane
  ///   cannot return early, so each test makes a mask and a face is crossed where every mask is set.
  /// - Why: past the boxes, a ray's walk is these tests, and most of a leaf's faces are missed.
  #[inline(always)]
  pub(crate) fn cross<S: Simd>(&self, simd: S, ray: &Ray, facing: Facing) -> Option<Bvh4Crossings> {
    let splat = |value: f32| f32x4::splat(simd, value);
    let direction: [f32x4<S>; 3] = Self::splat_vector(simd, ray.direction);
    let origin: [f32x4<S>; 3] = Self::splat_vector(simd, ray.origin);
    let first: [f32x4<S>; 3] = Self::load(simd, &self.corners[0]);
    let second: [f32x4<S>; 3] = Self::load(simd, &self.corners[1]);
    let third: [f32x4<S>; 3] = Self::load(simd, &self.corners[2]);
    let edge1: [f32x4<S>; 3] = [second[0] - first[0], second[1] - first[1], second[2] - first[2]];
    let edge2: [f32x4<S>; 3] = [third[0] - first[0], third[1] - first[1], third[2] - first[2]];
    let (zero, one, eps) = (splat(0.0), splat(1.0), splat(EPS));
    let pvec: [f32x4<S>; 3] = Self::cross_vectors(direction, edge2);
    let det: f32x4<S> = Self::dot(edge1, pvec);
    let tvec: [f32x4<S>; 3] = [origin[0] - first[0], origin[1] - first[1], origin[2] - first[2]];
    let qvec: [f32x4<S>; 3] = Self::cross_vectors(tvec, edge1);
    let inverse: f32x4<S> = one / det;
    let (u, v) = (Self::dot(tvec, pvec), Self::dot(direction, qvec));
    let (is_crossed, u, v): (mask32x4<S>, f32x4<S>, f32x4<S>) = match facing {
      Facing::Front => {
        let is_missed: mask32x4<S> = det.simd_lt(eps) | v.simd_lt(zero) | (u + v).simd_gt(det);

        (!is_missed & u.simd_ge(zero) & u.simd_le(det), u * inverse, v * inverse)
      }
      Facing::Both => {
        let (u, v) = (u * inverse, v * inverse);
        let is_missed: mask32x4<S> = (det.simd_gt(-eps) & det.simd_lt(eps)) | v.simd_lt(zero) | (u + v).simd_gt(one);

        (!is_missed & u.simd_ge(zero) & u.simd_le(one), u, v)
      }
    };
    let distance: f32x4<S> = Self::dot(edge2, qvec) * inverse;
    let is_crossed: mask32x4<S> = is_crossed & distance.simd_gt(zero) & distance.simd_le(splat(ray.range));
    let crossed: u8 = is_crossed.to_bitmask() as u8;

    (crossed != 0).then(|| {
      let store = |lanes: f32x4<S>| {
        let mut values: [f32; Self::WIDTH] = [0.0; Self::WIDTH];

        lanes.store_slice(&mut values);
        values
      };

      Bvh4Crossings {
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
  fn splat_vector<S: Simd>(simd: S, vector: Vec3A) -> [f32x4<S>; 3] {
    [
      f32x4::splat(simd, vector.x),
      f32x4::splat(simd, vector.y),
      f32x4::splat(simd, vector.z),
    ]
  }

  #[inline(always)]
  fn load<S: Simd>(simd: S, lanes: &[[f32; Self::WIDTH]; 3]) -> [f32x4<S>; 3] {
    [
      f32x4::from_slice(simd, &lanes[0]),
      f32x4::from_slice(simd, &lanes[1]),
      f32x4::from_slice(simd, &lanes[2]),
    ]
  }

  /// `a x b`, each product rounded, then the difference, as [`Triangle::cross`] takes it.
  #[inline(always)]
  fn cross_vectors<S: Simd>(a: [f32x4<S>; 3], b: [f32x4<S>; 3]) -> [f32x4<S>; 3] {
    [
      a[1] * b[2] - b[1] * a[2],
      a[2] * b[0] - b[2] * a[0],
      a[0] * b[1] - b[0] * a[1],
    ]
  }

  #[inline(always)]
  fn dot<S: Simd>(a: [f32x4<S>; 3], b: [f32x4<S>; 3]) -> f32x4<S> {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
  }
}
