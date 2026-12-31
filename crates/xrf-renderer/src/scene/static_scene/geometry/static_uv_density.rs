use xrf_math::glam::{Mat2, Vec2, Vec3};
use xrf_renderer_contract::{StaticGeometryWords, VertexLayout};

use crate::scene::static_scene::geometry::static_vertex::StaticVertex;

/// UV density of a mesh: the least units of each base coordinate per metre over its triangles.
///
/// A pixel's footprint in metres times it bounds the footprint on the texture from below, so the mip it selects is at
/// least as fine as any the mesh is sampled at.
pub(crate) struct StaticUvDensity;

impl StaticUvDensity {
  /// Triangle area in square metres, and UV area per square metre, below which a triangle shows no texture detail.
  const LEAST_AREA: f32 = 1e-8;
  const LEAST_UV_AREA: f32 = 1e-10;

  /// Returns the density over `count` indices from `start` of a mesh of `layout`, or `None` when none of its triangles
  /// shows texture detail.
  pub(crate) fn measure(layout: VertexLayout, words: &StaticGeometryWords, start: u32, count: u32) -> Option<Vec2> {
    words
      .indices
      .get(start as usize..start as usize + count as usize)?
      .as_chunks::<3>()
      .0
      .iter()
      .filter_map(|triangle| {
        Self::measure_triangle(triangle.map(|index| StaticVertex::read(layout, &words.words, index)))
      })
      .filter(|density| density.is_finite())
      .reduce(Vec2::min)
  }

  /// Returns a triangle's units of each coordinate per metre along the direction that keeps the other coordinate.
  ///
  /// Coordinates that do not cross at a right angle are lowered by it, so the footprint stays bounded whatever its
  /// direction.
  fn measure_triangle([a, b, c]: [StaticVertex; 3]) -> Option<Vec2> {
    let (first, second): (Vec3, Vec3) = (b.position - a.position, c.position - a.position);
    let along: Vec3 = first.try_normalize()?;
    let across: Vec3 = first.cross(second).cross(first).try_normalize()?;
    let edges: Mat2 = Mat2::from_cols(
      Vec2::new(first.length(), 0.0),
      Vec2::new(second.dot(along), second.dot(across)),
    );

    if edges.determinant() < Self::LEAST_AREA {
      return None;
    }

    let uv_per_metre: Mat2 = Mat2::from_cols(b.uv - a.uv, c.uv - a.uv) * edges.inverse();

    if uv_per_metre.determinant().abs() < Self::LEAST_UV_AREA {
      return None;
    }

    let metres_per_uv: Mat2 = uv_per_metre.inverse();
    let lengths: Vec2 = Vec2::new(metres_per_uv.x_axis.length(), metres_per_uv.y_axis.length());
    let skew: f32 = metres_per_uv.x_axis.dot(metres_per_uv.y_axis).abs() / (lengths.x * lengths.y);

    Some(1.0 / (lengths * (1.0 + skew).sqrt()))
  }
}
