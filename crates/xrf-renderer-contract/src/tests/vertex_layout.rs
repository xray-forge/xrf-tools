use xrf_math::glam::Vec3;

use crate::model::vertex_layout::VertexLayout;

/// Decodes the word as `vertex.wgsl` does: its bytes as `unorm8x4`, then `.zyx * 2 - 1`.
fn unpack(word: u32) -> Vec3 {
  let byte = |shift: u32| -> f32 { ((word >> shift) & 0xFF) as f32 / 255.0 * 2.0 - 1.0 };

  Vec3::new(byte(16), byte(8), byte(0))
}

#[test]
fn fills_a_missing_tangent_frame_with_the_three_axes() {
  for (word, axis) in [
    (VertexLayout::NEUTRAL_TANGENT, Vec3::X),
    (VertexLayout::NEUTRAL_BINORMAL, Vec3::Y),
    (VertexLayout::NEUTRAL_NORMAL, Vec3::Z),
  ] {
    assert_eq!(word, VertexLayout::pack_direction(axis.to_array()));
    assert!(
      unpack(word).normalize().abs_diff_eq(axis, 0.01),
      "{:?} unpacks off {axis}",
      unpack(word)
    );
  }
}
