use serde::{Deserialize, Serialize};

/// Counts of a geometry decompile, which account for every triangle the compiled level draws.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGeometryStats {
  /// Full-detail triangles read from the sectors' static visuals.
  pub static_triangles: usize,
  /// Faces of the sector shells.
  pub faces: usize,
  /// Shell faces that are two-sided, each folded from a triangle and its mirror.
  pub two_sided_faces: usize,
  /// Triangles dropped as exact repeats of another of their surface.
  pub repeated_triangles: usize,
  /// Full-detail triangles of the trees, summed over every placement.
  pub tree_triangles: usize,
  /// Tree models replaced by library trees.
  #[serde(default)]
  pub library_tree_models: usize,
  /// Multi-use tree models written.
  #[serde(default)]
  pub tree_models: usize,
  /// Placements of trees, library ones included.
  #[serde(default)]
  pub tree_placements: usize,
  /// Placements of library objects found in the static geometry.
  #[serde(default)]
  pub instances: usize,
  /// Distinct library objects those placements use.
  #[serde(default)]
  pub instance_objects: usize,
  /// Static triangles those placements took out of the shells, counted in [`Self::static_triangles`] too.
  #[serde(default)]
  pub instance_triangles: usize,
  /// Tree impostor visuals, which are not decompiled, since the Build makes them again.
  pub impostors: usize,
  /// Trees whose impostor strips were cut from the level's atlas.
  #[serde(default)]
  pub tree_impostors: usize,
  /// Static triangles dropped as copies of wall marks, counted in [`Self::static_triangles`] too.
  pub decal_triangles: usize,
  /// Static and collision-only triangles dropped as needles; the static ones are counted in [`Self::static_triangles`]
  /// too.
  #[serde(default)]
  pub needle_triangles: usize,
  /// Sectors that draw nothing, neither static geometry nor a placed object.
  pub empty_sectors: usize,
  /// Faces of the collision form, zero without one.
  pub collision_faces: usize,
  /// Collision faces only a tree's triangles lie on, such as trunks.
  pub tree_collision_faces: usize,
  /// Collision faces only a placed library object's collision-only triangles lie on.
  #[serde(default)]
  pub instance_collision_faces: usize,
  /// Faces of the collision object.
  pub collision_only_faces: usize,
  /// Polygons of `level.hom`.
  pub occluder_polygons: usize,
  /// Polygons of `level.som`.
  pub sound_occluder_polygons: usize,
  /// Sound occlusion factors that no game material has; their polygons take the material `default`.
  pub unmatched_sound_occlusion_factors: usize,
  /// Ladders folded back into objects of their own.
  #[serde(default)]
  pub ladders: usize,
  /// Ladders among them whose packet kept no game material.
  #[serde(default)]
  pub ladders_of_default_material: usize,
  /// Breakables folded back into objects of their own.
  #[serde(default)]
  pub breakables: usize,
  /// Breakables whose part the level lacks, which stay entities.
  #[serde(default)]
  pub breakables_without_part: usize,
  /// Parts no breakable names, written as objects the scene does not place.
  #[serde(default)]
  pub unplaced_breakables: usize,
}
