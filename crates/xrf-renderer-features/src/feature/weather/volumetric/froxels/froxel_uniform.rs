use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Settings of the froxel volume, as the shaders' `Froxels`.
///
/// `size` holds the froxels across, down and along the view, then the reach in metres, zero when no volume is drawn.
/// `params` holds the scattering strength, the anisotropy of the phase function, this frame's jitter along the view,
/// and one when the history is valid.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Froxels")]
pub(crate) struct FroxelUniform {
  pub size: Vec4,
  pub params: Vec4,
}
