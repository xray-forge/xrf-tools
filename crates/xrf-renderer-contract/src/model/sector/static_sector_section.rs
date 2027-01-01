use xrf_math::Aabb;

use crate::model::sector::static_sector_surface::StaticSectorSurface;
use crate::model::static_mesh_range::StaticMeshRange;

/// Part of a sector's baked geometry that one surface draws.
#[derive(Clone, Debug)]
pub struct StaticSectorSection {
  pub surface: StaticSectorSurface,
  /// Number of the level's meshes merged into it.
  pub mesh_count: u32,
  pub range: StaticMeshRange,
  /// Box around the vertices it draws, or `None` when it draws none.
  pub bounds: Option<Aabb>,
}
