use xrf_math::glam::Vec3A;
use xrf_math::simd::f32x8;
use xrf_math::simd::prelude::*;

use crate::ray::slab_entries::SlabEntries;

/// A ray as a box test takes it: its origin and the inverse of its direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SlabRay {
  origin: [f32; 3],
  /// Each component's inverse, a zero component of either sign as plus infinity.
  inverse: [f32; 3],
  /// Which of a box's two planes across each axis the ray meets first: 0 its low one, 1 its high one.
  near_sides: [usize; 3],
}

impl SlabRay {
  pub(crate) fn new(origin: Vec3A, direction: Vec3A) -> Self {
    // Adding zero turns a minus zero into plus zero, whose sign the infinite inverse then takes.
    let inverse: Vec3A = direction.recip().abs().copysign(direction + Vec3A::ZERO);

    Self {
      origin: origin.to_array(),
      inverse: inverse.to_array(),
      near_sides: inverse.to_array().map(|inverse| usize::from(inverse < 0.0)),
    }
  }

  /// Which of eight boxes the ray reaches within `reach` of its origin, and where it enters each. `planes` holds the
  /// boxes' low and high planes across each axis.
  ///
  /// - What: a lane a box. A box is entered at the furthest of its three near planes and left at the nearest of its
  ///   far ones. The ray's signs say which plane of an axis is the near one, the same in every lane.
  /// - Why: a ray's walk is mostly these tests, and eight together cost about what one does.
  /// - Gain: a walk over eight boxes a step takes 0.55 to 0.65 of the time of one over two, with the same hits (Ryzen 9
  ///   9950X3D, the `tracer` bench).
  ///
  /// A ray parallel to an axis meets the boxes' planes there at infinity. An origin exactly on such a plane gives a
  /// NaN, which the precise `min` and `max` pass over, so the plane bounds nothing: taken otherwise, the ray running
  /// along a box's face would miss the box.
  #[inline(always)]
  pub(crate) fn get_entries<S: Simd>(&self, simd: S, planes: &[[[f32; 8]; 2]; 3], reach: f32) -> SlabEntries {
    let mut near: f32x8<S> = f32x8::splat(simd, 0.0);
    let mut far: f32x8<S> = f32x8::splat(simd, reach);

    for (axis, planes) in planes.iter().enumerate() {
      let origin: f32x8<S> = f32x8::splat(simd, self.origin[axis]);
      let inverse: f32x8<S> = f32x8::splat(simd, self.inverse[axis]);
      // Masked so the compiler knows the side is one of the two.
      let side: usize = self.near_sides[axis] & 1;

      near = near.max_precise((f32x8::from_slice(simd, &planes[side]) - origin) * inverse);
      far = far.min_precise((f32x8::from_slice(simd, &planes[side ^ 1]) - origin) * inverse);
    }

    let mut distances: [f32; 8] = [0.0; 8];

    near.store_slice(&mut distances);

    SlabEntries {
      reached: near.simd_le(far).to_bitmask() as u8,
      distances,
    }
  }
}
