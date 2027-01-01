use xrf_renderer_core::ShaderStruct;

/// Uniform of FXAA and SMAA, matching WGSL's `Antialiasing`: one when the frame holds linear light, whose edges are
/// found in its reversibly tonemapped colour.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Antialiasing")]
pub(crate) struct AntialiasingUniform {
  pub linear: f32,
}
