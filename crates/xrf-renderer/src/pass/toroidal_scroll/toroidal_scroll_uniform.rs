use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Shift of a top-down map, read as `ToroidalScroll`: the offset in texels from a texel to its old position, across and
/// down, then the map's size in texels.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "ToroidalScroll")]
pub(crate) struct ToroidalScrollUniform {
  pub offset: Vec4,
}

impl ToroidalScrollUniform {
  pub(crate) fn new((across, down): (i32, i32), resolution: u32) -> Self {
    Self {
      offset: Vec4::new(across as f32, down as f32, resolution as f32, 0.0),
    }
  }
}
