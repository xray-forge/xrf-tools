use xrf_renderer_core::ShaderStruct;

/// Sampling and alpha test of a particle sprite, as `shaders/frame/particles.wgsl` reads it.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ParticleSurface")]
pub(crate) struct ParticleSurfaceRecord {
  /// Bindless slot of the base texture.
  pub texture: u32,
  pub flags: u32,
  /// Alpha a texel must exceed to be drawn, in `[0, 1]`.
  pub alpha_reference: f32,
  /// Bindless slot of the `l_special` pass's distortion texture.
  pub distortion: u32,
}

impl ParticleSurfaceRecord {
  /// `Texture clamp`: clamped to the edge instead of wrapped.
  pub(crate) const IS_CLAMPED: u32 = 1 << 0;
}
