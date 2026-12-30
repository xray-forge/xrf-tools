use xrf_math::glam::Vec3;

use crate::light::point::light_color::LightColor;

/// Light of a point as five tightly packed floats; `Color` in `light_points.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightGpuColor {
  rgb: [f32; 3],
  hemi: f32,
  sun: f32,
}

impl From<&LightGpuColor> for LightColor {
  fn from(color: &LightGpuColor) -> Self {
    Self {
      rgb: Vec3::from_array(color.rgb),
      hemi: color.hemi,
      sun: color.sun,
    }
  }
}
