use xrf_renderer_core::ShaderStruct;

/// `Glass` uniform of the refractive glass: how far it bends the background.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Glass")]
pub(crate) struct GlassUniform {
  pub refraction: f32,
}
