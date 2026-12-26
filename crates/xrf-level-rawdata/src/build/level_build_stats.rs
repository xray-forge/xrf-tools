use serde::Serialize;

/// Counts of what a build took from the scene and left out.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelBuildStats {
  /// Static objects whose meshes went into the geometry, without multi-use ones.
  pub static_objects: usize,
  /// Dynamic objects and occluders, which give no static geometry.
  pub other_objects: usize,
  pub faces: usize,
  /// Faces of occluder, breakable and climbable surfaces, which other files take.
  pub skipped_faces: usize,
  /// Faces of no area left out of objects and wall marks, and the degenerate and duplicate faces of breakables.
  pub invalid_faces: usize,
  pub static_lights: usize,
  pub dynamic_lights: usize,
  pub glows: usize,
  pub portals: usize,
  pub occluder_polygons: usize,
  pub sound_occluder_polygons: usize,
  /// Multi-use models, each built once.
  pub multi_use_models: usize,
  /// Placements of the multi-use models.
  pub multi_use_references: usize,
  /// Multi-use models with an impostor.
  pub impostors: usize,
  pub ai_map_nodes: usize,
  /// Detail objects the slots plant.
  pub detail_objects: usize,
  /// Textures merged into the detail atlas.
  pub detail_textures: usize,
  /// Breakables made of breakable faces.
  pub breakable_objects: usize,
  /// Ladders made of climbable faces.
  pub climbable_objects: usize,
  /// Breakable and climbable parts refused.
  pub refused_parts: usize,
}
