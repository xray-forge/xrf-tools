//! The engine's bloom weights and offsets, as `phase_bloom` sets them.

use xrf_math::glam::Vec4;

use crate::feature::image::bloom::bloom_filter::BloomFilter;
use crate::feature::image::bloom::bloom_uniform::BloomUniform;

/// All fifteen taps a filter reads: the centre once, every other weight on either side.
fn get_total(weights: &[Vec4; 2]) -> f32 {
  let [near, far] = weights;

  far.w + 2.0 * (near.element_sum() + far.truncate().element_sum())
}

/// The vanilla engine's blur across, `kernel_g 3` and `kernel_scale 0.7`, over a frame half as tall as it is wide.
fn blur_across() -> BloomFilter {
  BloomFilter {
    is_across: true,
    radius: 3.0,
    strength: 0.7,
    aspect: 0.5,
    is_one_sided: false,
  }
}

#[test]
fn a_blur_weighs_twice_its_strength_over_both_kernels() {
  // The vanilla engine's defaults: `kernel_g 3`, `kernel_scale 0.7`; each of `CalcGauss_wave`'s two kernels sums to the
  // strength.
  let weights: [Vec4; 2] = BloomUniform::get_wave(3.0, 0.7);

  assert!((get_total(&weights) - 1.4).abs() < 1e-5);
  // The centre weighs most, and the taps fall away from it.
  assert!(weights[1][3] > weights[0][0]);
  assert!(weights[0][0] > weights[0][3] && weights[0][3] > weights[1][2]);
}

#[test]
fn the_blur_down_takes_the_radius_by_the_frames_height_over_its_width() {
  let across: BloomUniform = BloomUniform::filter(blur_across());
  let down: BloomUniform = BloomUniform::filter(BloomFilter {
    is_across: false,
    ..blur_across()
  });

  assert_eq!(across.params, Vec4::new(1.0 / 256.0, 0.0, 0.0, 0.0));
  assert_eq!(down.params, Vec4::new(0.0, 1.0 / 256.0, 0.0, 0.0));
  assert_eq!(across.weights, BloomUniform::get_wave(3.0, 0.7));
  assert_eq!(down.weights, BloomUniform::get_wave(1.5, 0.7));
}

#[test]
fn the_extended_filter_reads_one_side_and_the_build_takes_the_threshold() {
  let one_sided: BloomFilter = BloomFilter {
    radius: 1.0,
    strength: 0.05,
    aspect: 1.0,
    is_one_sided: true,
    ..blur_across()
  };

  assert_eq!(BloomUniform::filter(one_sided).params[2], 1.0);
  assert_eq!(BloomUniform::build(0.25).params, Vec4::new(0.0, 0.0, 0.25, 0.0));
}
