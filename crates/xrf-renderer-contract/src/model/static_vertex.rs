use xrf_math::glam::{Vec2, Vec3};

use crate::model::vertex_layout::VertexLayout;

/// Position and base coordinate of a vertex, as the shaders decode them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StaticVertex {
  pub position: Vec3,
  pub uv: Vec2,
}

impl StaticVertex {
  /// Reads the vertex at `index` of a layout's `words`; one past them is zero.
  pub fn read(layout: VertexLayout, words: &[u32], index: u32) -> Self {
    let at: usize = index as usize * VertexLayout::STRIDE as usize;

    words
      .get(at..at + VertexLayout::STRIDE as usize)
      .map_or_else(Self::default, |vertex| Self {
        position: Self::get_position(vertex),
        uv: Self::get_base_uv(layout, vertex),
      })
  }

  /// Reads the position of the vertex at `index` of `words` in any layout, or `None` past them.
  pub fn read_position(words: &[u32], index: u32) -> Option<Vec3> {
    let at: usize = index as usize * VertexLayout::STRIDE as usize;

    words
      .get(at..at + VertexLayout::STRIDE as usize)
      .map(Self::get_position)
  }

  /// Returns the position of a vertex, given its words in any layout.
  pub fn get_position(vertex: &[u32]) -> Vec3 {
    Vec3::from_array([0, 1, 2].map(|axis| f32::from_bits(vertex[VertexLayout::POSITION + axis])))
  }

  /// Returns a vertex's base UV as `scene_base_uvs` decodes it: tree shorts over 2048, model floats, or baked shorts
  /// plus the fractions in the fourth bytes of the tangent and binormal, over 1024.
  fn get_base_uv(layout: VertexLayout, vertex: &[u32]) -> Vec2 {
    let word: u32 = vertex[VertexLayout::UV];
    let shorts: Vec2 = Vec2::new(
      f32::from((word as u16).cast_signed()),
      f32::from(((word >> 16) as u16).cast_signed()),
    );

    match layout {
      VertexLayout::Tree => shorts / 2048.0,
      VertexLayout::Model => Vec2::new(f32::from_bits(word), f32::from_bits(vertex[VertexLayout::EXTRA])),
      VertexLayout::Baked => {
        let fraction = |packed: u32| f32::from((packed >> 24) as u8) / 255.0;

        (shorts
          + Vec2::new(
            fraction(vertex[VertexLayout::TANGENT]),
            fraction(vertex[VertexLayout::BINORMAL]),
          ))
          / 1024.0
      }
    }
  }
}
