use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_core::ShaderStruct;

/// Corner of a particle's quad for `shaders/frame/particles.wgsl`: `FVF::LIT` in renderer space, plus its surface.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
pub(crate) struct ParticleVertex {
  pub position: Vec3,
  /// Red, green, blue and alpha bytes, red lowest, as `unpack4x8unorm` reads them.
  pub color: u32,
  pub uv: Vec2,
  /// Index among the level's particle surfaces.
  pub surface: u32,
  /// [`Self::IS_FIRST_PERSON`] or zero.
  pub flags: u32,
}

impl ParticleVertex {
  /// Corners in a quad, which `QuadIB` draws as two triangles.
  pub(crate) const CORNERS: u32 = 4;

  /// Drawn through the view's first-person lens; the position is still the true one.
  pub(crate) const IS_FIRST_PERSON: u32 = 1 << 0;
}
