use serde::{Deserialize, Serialize};
use xrf_collections::BTreeSet;

use crate::surfaces::level_compiler_shader_choice::LevelCompilerShaderChoice;

/// Counts and choices of a level's inferred surfaces.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSurfaceStats {
  /// Number of triangles with the same three points as a collision face.
  pub exact_triangles: usize,
  /// Number of triangles above a collision face found by a ray, since xrLC splits render faces that it keeps whole in
  /// the collision form.
  pub traced_triangles: usize,
  /// Number of triangles on no collision face, which xrLC built from a compiler shader without collision.
  pub uncollided_triangles: usize,
  /// Numbers of collision materials the game material library does not define; their faces take `default`.
  pub unknown_game_materials: BTreeSet<u16>,
  pub compiler_shaders: Vec<LevelCompilerShaderChoice>,
}
