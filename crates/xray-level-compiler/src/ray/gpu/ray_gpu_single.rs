use xrf_geometry::Ray;

/// Single ray toward a positioned light, with its result's index and the face it skips; `Single` in the shader.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RayGpuSingle {
  origin: [f32; 3],
  range: f32,
  direction: [f32; 3],
  index: u32,
  skip: u32,
  _pad: [u32; 3],
}

impl RayGpuSingle {
  /// Creates the record of `ray`, its result at `index`, skipping the face of code `skip`
  /// ([`crate::ray::gpu::ray_gpu_scene::RayGpuScene::get_skip`]).
  pub(crate) fn new(ray: &Ray, index: u32, skip: u32) -> Self {
    Self {
      origin: ray.origin.to_array(),
      range: ray.range,
      direction: ray.direction.to_array(),
      index,
      skip,
      _pad: [0; 3],
    }
  }
}
