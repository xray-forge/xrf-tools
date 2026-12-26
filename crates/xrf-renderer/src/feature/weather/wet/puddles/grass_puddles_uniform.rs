use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;

/// Places of the puddles, so that no grass is planted in their water (`shaders/grass/puddles.wgsl`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassPuddles")]
pub(crate) struct GrassPuddlesUniform {
  /// Window of the level surface: its centre in `x` and `z`, its half width, and the height it is seen from.
  pub surface: Vec4,
  /// Side of the surface in texels, its depth in metres, and the side of a site cell in metres.
  pub shape: Vec4,
  /// One when puddles are drawn, then the metres from the eye they are drawn to.
  pub state: Vec4,
}

impl GrassPuddlesUniform {
  /// Creates the uniform without puddles, from the window and shape of `LevelSurface::get_window`.
  pub(crate) fn new(surface: Vec4, shape: Vec4) -> Self {
    Self {
      surface,
      shape,
      state: Vec4::ZERO,
    }
  }

  /// Returns the uniform with puddles drawn out to `distance` metres from the eye.
  pub(crate) fn with_puddles(self, distance: f32) -> Self {
    Self {
      state: Vec4::new(1.0, distance, 0.0, 0.0),
      ..self
    }
  }
}
