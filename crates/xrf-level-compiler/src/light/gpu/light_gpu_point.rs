use xrf_math::glam::Vec3;

/// A point to light as `light_points.wgsl` reads it (`Point`): where it lies, what it faces, and the skip code of the
/// face its shadow rays pass.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightGpuPoint {
  position: [f32; 3],
  skip: u32,
  normal: [f32; 3],
  _pad: u32,
}

impl LightGpuPoint {
  /// The point at `position` facing `normal`, its rays passing the face of skip code `skip`.
  pub(crate) fn new(position: Vec3, normal: Vec3, skip: u32) -> Self {
    Self {
      position: position.to_array(),
      skip,
      normal: normal.to_array(),
      _pad: 0,
    }
  }

  /// Where it lies.
  pub(crate) fn get_position(&self) -> Vec3 {
    Vec3::from_array(self.position)
  }
}
