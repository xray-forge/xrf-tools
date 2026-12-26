use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

use crate::feature::image::bloom::bloom_filter::BloomFilter;
use crate::frame::targets::view_targets::ViewTargets;

/// Taps on each side of the centre in `bloom_filter.ps`.
const TAPS: usize = 7;

/// Uniform of one engine bloom stage, matching WGSL's `Bloom`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Bloom")]
pub(crate) struct BloomUniform {
  /// For the build, the threshold in `z`. For a blur, the target's texel size along its direction, then one when only
  /// the side behind is read.
  pub params: Vec4,
  /// Weights of `CalcGauss_wave`: taps one to four, then taps five to seven and the centre.
  pub weights: [Vec4; 2],
}

impl BloomUniform {
  /// Creates the uniform of `bloom_build.ps`, which subtracts `threshold` from the summed brightness.
  pub(crate) fn build(threshold: f32) -> Self {
    Self {
      params: Vec4::new(0.0, 0.0, threshold, 0.0),
      weights: [Vec4::ZERO; 2],
    }
  }

  /// Creates the uniform of `bloom_filter.ps`, with a radius of `kernel_g` texels across.
  ///
  /// The radius down is scaled by the frame's height over its width, as in the engine.
  pub(crate) fn filter(filter: BloomFilter) -> Self {
    let (width, height) = ViewTargets::BLOOM_SIZE;
    let (along, radius): ([f32; 2], f32) = if filter.is_across {
      ([1.0 / width as f32, 0.0], filter.radius)
    } else {
      ([0.0, 1.0 / height as f32], filter.radius * filter.aspect)
    };

    Self {
      params: Vec4::new(along[0], along[1], f32::from(u8::from(filter.is_one_sided)), 0.0),
      weights: Self::get_wave(radius, filter.strength),
    }
  }

  /// Returns the weights of `CalcGauss_wave`: the sum of two kernels of `strength`, one of `radius` and one of a third
  /// of it.
  pub(crate) fn get_wave(radius: f32, strength: f32) -> [Vec4; 2] {
    let [base, detail] = [radius, radius / 3.0].map(|it| Self::get_kernel(it, strength));
    let weights: [f32; TAPS + 1] = std::array::from_fn(|tap| base[tap] + detail[tap]);

    [
      Vec4::new(weights[1], weights[2], weights[3], weights[4]),
      Vec4::new(weights[5], weights[6], weights[7], weights[0]),
    ]
  }

  /// Returns the weights of `CalcGauss_k7`: the centre and seven taps of a Gaussian, all fifteen taps summing to
  /// `strength`.
  fn get_kernel(radius: f32, strength: f32) -> [f32; TAPS + 1] {
    // The console keeps the radius at one or more; this only guards the division.
    let radius: f32 = radius.max(0.01);
    let weights: [f32; TAPS + 1] = std::array::from_fn(|tap| (-((tap * tap) as f32) / (2.0 * radius * radius)).exp());
    let total: f32 = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();

    weights.map(|weight| strength * weight / total)
  }
}
