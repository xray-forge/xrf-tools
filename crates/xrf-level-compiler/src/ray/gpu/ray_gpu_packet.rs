use xrf_math::glam::Vec3;

use crate::ray::ray_group::RayGroup;

/// A directional light's packet as `shadow_rays.wgsl` reads it (`Packet`).
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub(crate) struct RayGpuPacket {
  toward: [f32; 3],
  lift: f32,
  facing: [u32; RayGroup::FACING_WORDS],
  first_origin: u32,
  first_ray: u32,
  range: f32,
  _pad: u32,
}

impl RayGpuPacket {
  /// The packet toward `toward` for `range`, its rays starting `lift` along it, from the points of `facing` whose
  /// origins start at `first_origin`, its answers from `first_ray`.
  pub(crate) fn new(
    toward: Vec3,
    lift: f32,
    range: f32,
    facing: [u32; RayGroup::FACING_WORDS],
    first_origin: u32,
    first_ray: u32,
  ) -> Self {
    Self {
      toward: toward.to_array(),
      lift,
      facing,
      first_origin,
      first_ray,
      range,
      _pad: 0,
    }
  }
}
