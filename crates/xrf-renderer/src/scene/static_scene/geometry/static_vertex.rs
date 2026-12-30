use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::StaticLayout;

/// Position and base coordinate of a vertex, as the shaders decode them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StaticVertex {
  pub position: Vec3,
  pub uv: Vec2,
}

impl StaticVertex {
  /// Reads the vertex at `index` of a layout's `words`; one past them is zero.
  pub(crate) fn read(layout: StaticLayout, words: &[u32], index: u32) -> Self {
    let at: usize = index as usize * StaticLayout::STRIDE as usize;

    words
      .get(at..at + StaticLayout::STRIDE as usize)
      .map_or_else(Self::default, |vertex| Self {
        position: Vec3::from_array([0, 1, 2].map(|axis| f32::from_bits(vertex[StaticLayout::POSITION + axis]))),
        uv: Self::get_base_uv(layout, vertex),
      })
  }

  /// Returns a vertex's base UV as `scene_base_uvs` decodes it: tree shorts over 2048, model floats, or baked shorts
  /// plus the fractions in the fourth bytes of the tangent and binormal, over 1024.
  fn get_base_uv(layout: StaticLayout, vertex: &[u32]) -> Vec2 {
    let word: u32 = vertex[StaticLayout::UV];
    let shorts: Vec2 = Vec2::new(
      f32::from((word as u16).cast_signed()),
      f32::from(((word >> 16) as u16).cast_signed()),
    );

    match layout {
      StaticLayout::Tree => shorts / 2048.0,
      StaticLayout::Model => Vec2::new(f32::from_bits(word), f32::from_bits(vertex[StaticLayout::EXTRA])),
      StaticLayout::Baked => {
        let fraction = |packed: u32| f32::from((packed >> 24) as u8) / 255.0;

        (shorts
          + Vec2::new(
            fraction(vertex[StaticLayout::TANGENT]),
            fraction(vertex[StaticLayout::BINORMAL]),
          ))
          / 1024.0
      }
    }
  }
}
