use xrf_math::glam::Vec3;

/// Point to light, with its normal and the skip code of the face its shadow rays skip; `Point` in `light_points.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightGpuPoint {
  position: [f32; 3],
  skip: u32,
  normal: [f32; 3],
  _pad: u32,
}

impl LightGpuPoint {
  /// Creates the record of a point whose rays skip the face of code `skip`.
  pub(crate) fn new(position: Vec3, normal: Vec3, skip: u32) -> Self {
    Self {
      position: position.to_array(),
      skip,
      normal: normal.to_array(),
      _pad: 0,
    }
  }

  /// Returns the point's position.
  pub(crate) fn get_position(&self) -> Vec3 {
    Vec3::from_array(self.position)
  }
}
