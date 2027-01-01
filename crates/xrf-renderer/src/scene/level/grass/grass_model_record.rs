use xrf_math::glam::{Vec2, Vec3, Vec3Swizzles, Vec4};
use xrf_renderer_contract::{RenderGrassModel, StaticVertex};
use xrf_renderer_core::ShaderStruct;

/// Model as the grass's passes read it: its waving, texture slot, alpha reference and its run of indices in the arena.
///
/// The shape is its smallest and largest planted scale, then the radius of the sphere around its box and the box's
/// height.
///
/// The spread is how far its vertices reach from its foot across the ground, by which a traced hit counts the ground as
/// covered.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassModel")]
pub(crate) struct GrassModelRecord {
  pub shape: Vec4,
  pub is_waving: f32,
  pub texture: u32,
  pub alpha_reference: f32,
  pub index_count: u32,
  pub first_index: u32,
  pub spread: f32,
  pub pad: [u32; 2],
}

impl GrassModelRecord {
  /// Creates the record of `model`, which samples the slot `texture` and whose indices start at `first_index` of the
  /// arena.
  pub(crate) fn of(model: &RenderGrassModel, texture: u32, first_index: u32) -> Self {
    let positions = || model.vertices.iter().map(|vertex: &StaticVertex| vertex.position);
    let size: Vec3 = positions()
      .reduce(Vec3::max)
      .zip(positions().reduce(Vec3::min))
      .map_or(Vec3::ZERO, |(highest, lowest)| highest - lowest);

    Self {
      shape: Vec4::new(model.min_scale, model.max_scale, size.length() * 0.5, size.y),
      is_waving: if model.is_waving { 1.0 } else { 0.0 },
      texture,
      alpha_reference: model.cutoff,
      index_count: model.indices.len() as u32,
      first_index,
      spread: positions()
        .map(|position| Vec2::length(position.xz()))
        .fold(0.0, f32::max),
      pad: [0; 2],
    }
  }

  /// Returns how far the largest tuft of the model reaches past the ground under it, in metres.
  pub(crate) fn get_reach(&self) -> f32 {
    self.shape.x.max(self.shape.y) * (self.shape.z + self.shape.w)
  }
}
