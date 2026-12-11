use std::cmp::Ordering;

use xrf_level::LevelVertex;
use xrf_math::{Vector2d, Vector3d};

use crate::object::decompile::geometry::source::surface_dress::SurfaceDress;

/// One visual of a compiled level, as the decompile takes it: its dress and full-detail triangles, in the level's space
/// for static geometry and in a tree's own until its placement is applied.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelVisualGeometry {
  pub texture: String,
  pub shader: String,
  /// The compiler shader and game material its surface takes, the editor's defaults until inferred.
  pub dress: SurfaceDress,
  pub vertices: Vec<LevelVertex>,
  /// Three a triangle, into [`Self::vertices`].
  pub indices: Vec<u16>,
}

impl LevelVisualGeometry {
  /// Geometry of bare triangles, such as collision faces or occluder polygons: each corner takes its face normal and
  /// the texture spans each triangle once, a mirror as the triangle it mirrors, split into parts that fit `u16` indices.
  pub fn of_triangles(texture: &str, shader: &str, dress: &SurfaceDress, triangles: &[[Vector3d; 3]]) -> Vec<Self> {
    triangles
      .chunks(usize::from(u16::MAX) / 3)
      .map(|run| {
        let vertices: Vec<LevelVertex> = run.iter().flat_map(Self::get_bare_corners).collect();

        Self {
          texture: String::from(texture),
          shader: String::from(shader),
          dress: dress.clone(),
          indices: (0..vertices.len()).map(|index| index as u16).collect(),
          vertices,
        }
      })
      .collect()
  }

  /// A bare triangle's corners: its own normal at each, straight up where it has none, and a texture coordinate by
  /// where the corner stands among the three, whatever order they come in, so a mirror is mapped alike and still folds.
  fn get_bare_corners(points: &[Vector3d; 3]) -> [LevelVertex; 3] {
    let [a, b, c] = points;
    let cross: Vector3d = (b - a).cross(&(c - a));
    let length: f32 = cross.length();
    let normal: Vector3d = if length.is_normal() {
      &cross / length
    } else {
      Vector3d::new(0.0, 1.0, 0.0)
    };
    let is_before = |first: &Vector3d, second: &Vector3d| {
      first
        .to_array()
        .iter()
        .zip(second.to_array())
        .map(|(first, second)| first.total_cmp(&second))
        .find(|order| order.is_ne())
        .is_some_and(Ordering::is_lt)
    };

    points.map(|position| LevelVertex {
      position,
      normal,
      tangent: None,
      binormal: None,
      texture_coordinate: match points.iter().filter(|other| is_before(other, &position)).count() {
        0 => Vector2d::new(0.0, 0.0),
        1 => Vector2d::new(1.0, 0.0),
        _ => Vector2d::new(0.0, 1.0),
      },
      lightmap_coordinate: None,
      color: None,
      hemi: 0,
    })
  }
}
