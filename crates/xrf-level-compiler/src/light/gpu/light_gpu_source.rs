use crate::light::source::light_source::LightSource;

/// A light as `light_points.wgsl` reads it (`Light`).
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct LightGpuSource {
  position: [f32; 3],
  range_squared: f32,
  toward: [f32; 3],
  energy: f32,
  diffuse: [f32; 3],
  falloff: f32,
  attenuation: [f32; 3],
  is_directional: u32,
}

impl From<&LightSource> for LightGpuSource {
  fn from(light: &LightSource) -> Self {
    Self {
      position: light.position.to_array(),
      range_squared: light.range_squared,
      toward: (-light.direction).to_array(),
      energy: light.energy,
      diffuse: light.diffuse.to_array(),
      falloff: light.falloff,
      attenuation: light.attenuation,
      is_directional: u32::from(light.is_directional),
    }
  }
}
