use xrf_math::glam::Vec4;
use xrf_renderer_core::ShaderStruct;
use xrf_visual::DetailsModel;

/// Detail model as the grass's passes read it: its scale range, bounds, waving, texture slot, alpha reference and first
/// index in the arena.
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
  /// Creates the record of `model`, with its texture slot, its alpha `reference` out of 255, its
  /// `(first_index, index_count)` in the arena, and its `spread` across the ground.
  pub(crate) fn of(
    model: &DetailsModel,
    texture: u32,
    reference: u8,
    (first_index, index_count): (u32, u32),
    spread: f32,
  ) -> Self {
    Self {
      shape: Vec4::new(model.min_scale, model.max_scale, model.radius, model.height),
      is_waving: if model.is_waving { 1.0 } else { 0.0 },
      texture,
      alpha_reference: f32::from(reference) / 255.0,
      index_count,
      first_index,
      spread,
      pad: [0; 2],
    }
  }
}
