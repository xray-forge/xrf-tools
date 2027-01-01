use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Direction of the refractive water's reflection blur, as the shader's `WaterBlur`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "WaterBlur")]
pub(crate) struct WaterBlurUniform {
  /// Direction in `xy`, then the ratio of the source's size to the target's.
  pub direction: Vec4,
}

impl WaterBlurUniform {
  /// Most half-size texels between a blurred texel and one it reads: the six taps of `frame/water_blur.wgsl` on each
  /// side, at most two texels apart, and one more for the filter.
  pub(crate) const REACH: u32 = 13;

  /// Horizontal blur, from the reflection into a target of half its size.
  pub(crate) const ACROSS: Self = Self {
    direction: Vec4::new(1.0, 0.0, 2.0, 0.0),
  };
  /// Vertical blur, between targets of the same size.
  pub(crate) const DOWN: Self = Self {
    direction: Vec4::new(0.0, 1.0, 1.0, 0.0),
  };
}
