use xrf_math::Vector2d;

/// Texture and texture coordinates of an alpha face; `AlphaFace` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RayGpuAlphaFace {
  corners: [[f32; 2]; 3],
  texture: u32,
  _pad: u32,
}

impl RayGpuAlphaFace {
  /// Creates the record of a face from `ShadowMaterials::get_alpha_faces`.
  pub(crate) fn of((texture, coordinates): (u32, [Vector2d; 3])) -> Self {
    Self {
      corners: coordinates.map(|corner| [corner.x, corner.y]),
      texture,
      _pad: 0,
    }
  }
}
