use std::ops::Range;

use xrf_material::XraySurfaceDescriptor;
use xrf_visual::SectorSurface;

use crate::model::static_mesh_cluster::StaticMeshCluster;

/// Submesh of a packed model.
#[derive(Clone, Debug)]
pub struct StaticModelPart {
  /// Range of the submesh in the model's indices.
  pub indices: Range<u32>,
  /// Clusters of that range, counted in the model's indices.
  pub clusters: Vec<StaticMeshCluster>,
  /// Shader and base texture, named as in a sector's surface.
  pub surface: SectorSurface,
  pub descriptor: Option<XraySurfaceDescriptor>,
}
