use serde::Serialize;

/// Counts of the surfaces a decompile inferred.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelDecompileSurfaces {
  /// Number of triangles with the same three points as a collision face.
  pub exact_triangles: usize,
  /// Number of triangles above a collision face found by a short ray.
  pub traced_triangles: usize,
  /// Number of triangles on no collision face.
  pub uncollided_triangles: usize,
  /// Number of compiler shaders chosen, one per engine shader and kind of evidence.
  pub compiler_shaders: usize,
  /// Number of collision materials the game material library does not define.
  pub unknown_game_materials: usize,
}
