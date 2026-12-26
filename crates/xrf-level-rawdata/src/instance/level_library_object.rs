use std::path::PathBuf;

use xrf_math::glam::DVec3;

use crate::instance::level_library_triangle::LevelLibraryTriangle;

/// Library object to look for in a compiled level, by the triangles of its surfaces that render, in its own space.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelLibraryObject {
  /// Path under the library's root without the extension, joined by `\`, which a scene object's `reference_name` holds.
  pub reference: String,
  pub path: PathBuf,
  /// Mesh names, which the sectors holding a placement name.
  pub meshes: Vec<String>,
  /// Rendered triangles, the largest first.
  pub triangles: Vec<LevelLibraryTriangle>,
  /// Triangles that collide without rendering, which xrLC writes only to the collision form.
  pub collision: Vec<[DVec3; 3]>,
  /// Area of the rendered triangles, in square metres.
  pub area: f64,
}
