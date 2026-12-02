use xrf_renderer_core::ShaderStruct;

/// What FXAA and SMAA read as their `Antialiasing`: one where the frame holds linear light, whose edges they find over
/// its reversibly tonemapped colour.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Antialiasing")]
pub(crate) struct AntialiasingUniform {
  pub linear: f32,
}
