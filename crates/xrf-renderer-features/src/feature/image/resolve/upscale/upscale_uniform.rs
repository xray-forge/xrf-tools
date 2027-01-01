use xrf_math::glam::Vec2;
use xrf_renderer_core::ShaderStruct;

/// Uniform of the upscale passes, matching WGSL's `Upscale`: the viewport's size, RCAS's sharpness, and one when the
/// frame holds linear light, which both read through their reversible tonemap.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Upscale")]
pub(crate) struct UpscaleUniform {
  pub output_size: Vec2,
  pub sharpness: f32,
  pub linear: f32,
}
