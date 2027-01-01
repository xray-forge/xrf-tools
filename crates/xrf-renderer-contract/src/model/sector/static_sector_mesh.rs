use crate::model::sector::static_sector_place::StaticSectorPlace;
use crate::model::sector::static_sector_surface::StaticSectorSurface;
use crate::model::static_geometry_words::StaticGeometryWords;
use crate::model::static_mesh_range::StaticMeshRange;
use crate::model::vertex_layout::VertexLayout;

/// Mesh that a sector draws in many places, held once in its own space.
#[derive(Clone, Debug)]
pub struct StaticSectorMesh {
  pub surface: StaticSectorSurface,
  /// Layout of its vertices: baked, or a tree's.
  pub layout: VertexLayout,
  pub geometry: StaticGeometryWords,
  /// Detail levels, finest first, one of which each place draws. Their ranges lie in its indices and may overlap.
  pub bands: Vec<StaticMeshRange>,
  /// Number of steps between the finest detail and the coarsest, which the bands divide evenly; at least one.
  pub detail_steps: u32,
  pub places: Vec<StaticSectorPlace>,
}
