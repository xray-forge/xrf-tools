use std::ops::Range;

use xrf_material::XraySurfaceDescriptor;
use xrf_visual::SectorSurface;

use crate::model::static_mesh_cluster::StaticMeshCluster;

/// One submesh of a packed model: its run of the model's indices, the clusters it is cut into, and what it wears.
#[derive(Clone, Debug)]
pub struct StaticModelPart {
  /// Its run of the model's indices.
  pub indices: Range<u32>,
  /// The clusters of its run, counted in the model's indices.
  pub clusters: Vec<StaticMeshCluster>,
  /// Its shader and base texture, as a sector names a surface.
  pub surface: SectorSurface,
  pub descriptor: Option<XraySurfaceDescriptor>,
}
