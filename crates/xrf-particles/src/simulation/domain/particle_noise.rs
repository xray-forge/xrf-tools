use std::sync::OnceLock;

use xrf_math::glam::Vec3;
use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch, f32x4};

use crate::simulation::domain::particle_noise_axis::ParticleNoiseAxis;
use crate::simulation::domain::particle_random::ParticleRandom;

/// `noise.cpp`: Perlin gradient noise, with tables filled from `srand(1)` as `noise3Init` does.
pub(crate) struct ParticleNoise {
  /// Lattice indices below [`Self::TABLE`], as bytes so a sum of two indexes the tables without a bounds check.
  permutation: [u8; Self::TABLE + Self::TABLE + 2],
  /// Unit vectors with a zero fourth value, so four of them load as SIMD vectors.
  gradients: [[f32; 4]; Self::TABLE + Self::TABLE + 2],
}

impl ParticleNoise {
  /// `B`, the lattice period.
  const TABLE: usize = 256;

  /// `fractalsum3`'s frequency step between octaves.
  const LACUNARITY: f32 = 2.059;

  /// Returns the tables, built on first use.
  pub(crate) fn get() -> &'static Self {
    static NOISE: OnceLock<ParticleNoise> = OnceLock::new();

    NOISE.get_or_init(Self::new)
  }

  /// Fills the tables, `noise3Init`.
  fn new() -> Self {
    let table: usize = Self::TABLE;
    let signed_table: i32 = i32::try_from(table).expect("the lattice period fits the engine's `int`");
    let mut random: ParticleRandom = ParticleRandom::new(1);
    let mut permutation: [u8; Self::TABLE + Self::TABLE + 2] = [0; Self::TABLE + Self::TABLE + 2];
    let mut gradients: [[f32; 4]; Self::TABLE + Self::TABLE + 2] = [[0.0; 4]; Self::TABLE + Self::TABLE + 2];

    for gradient in gradients.iter_mut().take(table) {
      let mut vector: [f32; 3];
      let mut length_squared: f32;

      loop {
        vector = [0.0; 3];

        for component in &mut vector {
          *component = ((random.next_integer() % (2 * signed_table)) - signed_table) as f32 / table as f32;
        }

        length_squared = vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2];

        if length_squared <= 1.0 {
          break;
        }
      }

      let length: f32 = length_squared.sqrt();

      *gradient = [vector[0] / length, vector[1] / length, vector[2] / length, 0.0];
    }

    for (index, slot) in (0..=u8::MAX).zip(permutation.iter_mut()) {
      *slot = index;
    }

    let mut index: usize = table;

    while index > 0 {
      let swapped: usize = random.next_integer() as usize % table;

      permutation.swap(index, swapped);
      index -= 2;
    }

    for index in 0..table + 2 {
      permutation[table + index] = permutation[index];
      gradients[table + index] = gradients[index];
    }

    Self { permutation, gradients }
  }

  /// Returns `fractalsum3` at each of four points: octaves of noise, each at 2.059 times the last frequency and
  /// weighted by its inverse.
  pub(crate) fn fractal_sums(&self, points: [Vec3; 4], frequency: f32, octaves: i32) -> [f32; 4] {
    dispatch!(Level::new(), simd => self.sum_octaves(simd, points, frequency, octaves))
  }

  /// Computes [`Self::fractal_sums`] with SIMD.
  ///
  /// - What: each of the four points has a lane, and every step runs for all four at once. Only the table lookups run
  ///   one at a time, since each depends on the one before.
  /// - Why: turbulence needs the noise at a particle and one step from it along each axis, so always at four points,
  ///   and that is most of a busy effect's frame.
  /// - Gain: a frame of 200 effects takes 0.6 of the time on an M3 Pro, with the same bits.
  #[inline(always)]
  fn sum_octaves<S: Simd>(&self, simd: S, points: [Vec3; 4], frequency: f32, octaves: i32) -> [f32; 4] {
    let x: f32x4<S> = f32x4::from_slice(simd, &points.map(|point| point.x));
    let y: f32x4<S> = f32x4::from_slice(simd, &points.map(|point| point.y));
    let z: f32x4<S> = f32x4::from_slice(simd, &points.map(|point| point.z));
    let boost: f32 = frequency;
    let mut frequency: f32 = frequency;
    let mut sums: f32x4<S> = f32x4::splat(simd, 0.0);

    for _ in 0..octaves {
      let scale: f32x4<S> = f32x4::splat(simd, frequency);

      sums += self.sample(simd, x * scale, y * scale, z * scale) / scale;
      frequency *= Self::LACUNARITY;
    }

    (sums * f32x4::splat(simd, boost)).into()
  }

  /// Returns `noise3` at each of four points.
  #[inline(always)]
  fn sample<S: Simd>(&self, simd: S, x: f32x4<S>, y: f32x4<S>, z: f32x4<S>) -> f32x4<S> {
    let [x, y, z]: [ParticleNoiseAxis<S>; 3] = [x, y, z].map(|axis| ParticleNoiseAxis::new(simd, axis));
    let corners: [[f32x4<S>; 4]; 8] = self.read_corners(simd, &x, &y, &z);
    // `AT`: the dot product of a corner's gradient and the points' offsets from the corner.
    let at = |corner: usize, x: f32x4<S>, y: f32x4<S>, z: f32x4<S>| {
      let [gradient_x, gradient_y, gradient_z, _] = corners[corner];

      x * gradient_x + y * gradient_y + z * gradient_z
    };
    let curve = |t: f32x4<S>| t * t * (f32x4::splat(simd, 3.0) - f32x4::splat(simd, 2.0) * t);
    let lerp = |t: f32x4<S>, a: f32x4<S>, b: f32x4<S>| a + t * (b - a);
    let [across, down, deep]: [f32x4<S>; 3] = [x.near, y.near, z.near].map(curve);

    let near: f32x4<S> = lerp(
      down,
      lerp(across, at(0, x.near, y.near, z.near), at(1, x.far, y.near, z.near)),
      lerp(across, at(2, x.near, y.far, z.near), at(3, x.far, y.far, z.near)),
    );
    let far: f32x4<S> = lerp(
      down,
      lerp(across, at(4, x.near, y.near, z.far), at(5, x.far, y.near, z.far)),
      lerp(across, at(6, x.near, y.far, z.far), at(7, x.far, y.far, z.far)),
    );

    f32x4::splat(simd, 1.5) * lerp(deep, near, far)
  }

  /// Returns the gradients at the eight corners of each point's cell, by component, in [`Self::find_corners`]' order.
  /// Points sharing one cell share one lookup.
  #[inline(always)]
  fn read_corners<S: Simd>(
    &self,
    simd: S,
    x: &ParticleNoiseAxis<S>,
    y: &ParticleNoiseAxis<S>,
    z: &ParticleNoiseAxis<S>,
  ) -> [[f32x4<S>; 4]; 8] {
    let find = |point: usize| self.find_corners([x.cells[point], y.cells[point], z.cells[point]]);

    if x.is_shared() && y.is_shared() && z.is_shared() {
      return find(0).map(|index| self.gradients[index].map(|component| f32x4::splat(simd, component)));
    }

    let found: [[usize; 8]; 4] = std::array::from_fn(find);

    std::array::from_fn(|corner| {
      let gradients: [[f32; 4]; 4] = std::array::from_fn(|point| self.gradients[found[point][corner]]);

      f32x4::load_four_interleaved(simd, gradients.as_flattened())
    })
  }

  /// Returns the table indices of a cell's corner gradients: `x` near then far, within `y` near then far, within `z`
  /// near then far.
  #[inline(always)]
  fn find_corners(&self, cell: [i32; 3]) -> [usize; 8] {
    // Masking the unsigned bits keeps the same low ones as the engine's `int` mask, negative or not.
    let near: [usize; 3] = cell.map(|at| at.cast_unsigned() as usize & (Self::TABLE - 1));
    let far: [usize; 3] = near.map(|at| (at + 1) & (Self::TABLE - 1));
    let left: usize = usize::from(self.permutation[near[0]]);
    let right: usize = usize::from(self.permutation[far[0]]);
    let columns: [usize; 4] =
      [left + near[1], right + near[1], left + far[1], right + far[1]].map(|at| usize::from(self.permutation[at]));

    std::array::from_fn(|corner| columns[corner % 4] + if corner < 4 { near[2] } else { far[2] })
  }
}

#[cfg(test)]
mod tests {
  use xrf_math::glam::Vec3;

  use super::ParticleNoise;

  /// Returns the engine's scalar `noise3`, as the reference.
  fn sample_plainly(noise: &ParticleNoise, point: Vec3) -> f32 {
    let shifted: Vec3 = point + Vec3::splat(10_000.0);
    let cell: [i32; 3] = shifted.to_array().map(|at| at as i32);
    let near: Vec3 = shifted - Vec3::from(cell.map(|at| at as f32));
    // Each bit of a corner index picks the far side of one axis.
    let at = |corner: usize| {
      let index = |axis: usize| (cell[axis].cast_unsigned() as usize + ((corner >> axis) & 1)) % ParticleNoise::TABLE;
      let side = |axis: usize| near[axis] - ((corner >> axis) & 1) as f32;
      let column: usize = usize::from(noise.permutation[usize::from(noise.permutation[index(0)]) + index(1)]);
      let [x, y, z, _] = noise.gradients[column + index(2)];

      side(0) * x + side(1) * y + side(2) * z
    };
    let curve = |t: f32| t * t * (3.0 - 2.0 * t);
    let lerp = |t: f32, a: f32, b: f32| a + t * (b - a);
    let row = |corner: usize| lerp(curve(near.x), at(corner), at(corner + 1));
    let side = |corner: usize| lerp(curve(near.y), row(corner), row(corner + 2));

    1.5 * lerp(curve(near.z), side(0), side(4))
  }

  #[test]
  fn fills_unit_gradients_and_repeats_the_tables_past_the_period() {
    let noise: &ParticleNoise = ParticleNoise::get();

    for index in 0..256 {
      let [x, y, z, _] = noise.gradients[index];

      assert!(((x * x + y * y + z * z).sqrt() - 1.0).abs() < 1e-5);
      assert_eq!(noise.gradients[256 + index], noise.gradients[index]);
      assert_eq!(noise.permutation[256 + index], noise.permutation[index]);
    }
  }

  #[test]
  fn is_zero_on_every_lattice_point() {
    let points: [Vec3; 4] = [
      Vec3::new(3.0, -7.0, 12.0),
      Vec3::ZERO,
      Vec3::new(-1.0, 255.0, 256.0),
      Vec3::new(900.0, 1.0, -300.0),
    ];

    assert_eq!(ParticleNoise::get().fractal_sums(points, 1.0, 1), [0.0; 4]);
  }

  // The small step keeps the four points in one cell; the others spread them over several.
  #[test]
  fn sums_four_points_at_once_as_one_at_a_time() {
    let noise: &ParticleNoise = ParticleNoise::get();
    let point: Vec3 = Vec3::new(-3.4, 20.3, 0.45);

    for step in [0.01, 0.7, 40.0] {
      let points: [Vec3; 4] = [
        point,
        point + Vec3::X * step,
        point + Vec3::Y * step,
        point - Vec3::Z * step,
      ];
      let expected: [f32; 4] = points.map(|point| {
        let frequency: f32 = 0.8;
        let finer: f32 = frequency * ParticleNoise::LACUNARITY;

        (sample_plainly(noise, point * frequency) / frequency + sample_plainly(noise, point * finer) / finer)
          * frequency
      });

      assert_eq!(noise.fractal_sums(points, 0.8, 2), expected, "a step of {step}");
    }
  }

  #[test]
  fn sums_no_octaves_to_nothing() {
    let points: [Vec3; 4] = [Vec3::new(0.3, 0.4, 0.5); 4];

    assert_eq!(ParticleNoise::get().fractal_sums(points, 2.0, 0), [0.0; 4]);
  }
}
