use xrf_renderer_core::ShaderStruct;

/// `Distort` uniform of the distortion before the resolve: how far the target moves the frame, as a share of the screen
/// (`def_distort`), and whether a bloom is drawn for its `z` to blur the frame towards.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Distort")]
pub(crate) struct DistortUniform {
  pub strength: f32,
  pub is_blurred: u32,
}
