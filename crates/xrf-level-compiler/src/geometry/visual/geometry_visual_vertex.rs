use xrf_math::{Vector2d, Vector3d};

use crate::geometry::surface::geometry_basis::GeometryBasis;
use crate::light::point::light_color::LightColor;

/// Vertex of a visual before quantization, `OGF_Vertex`.
///
/// Welding ignores the light, so the first corner's is kept.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeometryVisualVertex {
  pub position: Vector3d,
  pub normal: Vector3d,
  pub basis: GeometryBasis,
  pub texture_coordinate: Vector2d,
  /// Lightmap coordinate of a lightmapped or implicitly lit visual, `None` for a vertex-lit one.
  pub lightmap_coordinate: Option<Vector2d>,
  /// Light, `OGF_Vertex::Color`: the sky term, with static light and sun for a vertex-lit visual.
  pub light: LightColor,
}
