use xrf_math::glam::{Vec2, Vec3};
use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::geometry::static_vertex::StaticVertex;

/// A cut-out triangle's density word, read by the trace's hole test instead of its corners (`cut_out_lod` in
/// `shaders/common/scene_trace.wgsl`).
///
/// Low half: fixed-point log2 of base UV units per metre in geometry space. High half: the triangle normal, octahedral,
/// a byte per channel, for an unevenly scaled instance (`StaticTraceInstance`).
pub(crate) struct StaticTraceDensity;

impl StaticTraceDensity {
  /// Fixed-point steps per unit of the logarithm, a 256th of a mip level, and the bias that keeps it unsigned for
  /// densities from 2⁻¹²⁸ to 2¹²⁸.
  pub(crate) const STEPS: f32 = 256.0;
  pub(crate) const BIAS: f32 = 128.0;

  /// Returns the density word of each triangle in `indices`, over vertices in the layout's `words`.
  ///
  /// A triangle without area gets the highest density, and one without UV area the lowest. A corner past `words` reads
  /// as zero.
  pub(crate) fn measure(layout: StaticLayout, words: &[u32], indices: &[u32]) -> Vec<u32> {
    indices
      .as_chunks::<3>()
      .0
      .iter()
      .map(|triangle| Self::pack(triangle.map(|index| StaticVertex::read(layout, words, index))))
      .collect()
  }

  /// Packs a triangle's word from its corners' positions and base UVs.
  fn pack([a, b, c]: [StaticVertex; 3]) -> u32 {
    let across: Vec3 = (b.position - a.position).cross(c.position - a.position);
    let area: f32 = across.length();
    let uv_area: f32 = (b.uv - a.uv).perp_dot(c.uv - a.uv).abs();
    let logarithm: f32 = if uv_area == 0.0 {
      -Self::BIAS
    } else if area == 0.0 {
      Self::BIAS
    } else {
      0.5 * (uv_area / area).log2()
    };
    let stored: u32 = ((logarithm + Self::BIAS) * Self::STEPS)
      .round()
      .clamp(0.0, f32::from(u16::MAX)) as u32;
    let [x, y]: [u32; 2] = Self::encode_direction(across.try_normalize().unwrap_or(Vec3::Z))
      .to_array()
      .map(|value| ((value.clamp(-1.0, 1.0) * 0.5 + 0.5) * 255.0).round() as u32);

    stored | (x << 16) | (y << 24)
  }

  /// Encodes a unit direction as `octahedral_encode` in `shaders/common/octahedral.wgsl` does.
  fn encode_direction(direction: Vec3) -> Vec2 {
    let folded: Vec3 = direction / (direction.x.abs() + direction.y.abs() + direction.z.abs());
    let sign = |value: f32| if value >= 0.0 { 1.0 } else { -1.0 };

    if folded.z >= 0.0 {
      folded.truncate()
    } else {
      Vec2::new(
        (1.0 - folded.y.abs()) * sign(folded.x),
        (1.0 - folded.x.abs()) * sign(folded.y),
      )
    }
  }
}
