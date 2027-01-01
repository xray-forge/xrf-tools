use std::ops::Range;

use xrf_material::Material;

use crate::model::static_mesh_cluster::StaticMeshCluster;

/// Submesh of a packed model.
#[derive(Clone, Debug)]
pub struct StaticModelPart {
  /// Range of the submesh in the model's indices.
  pub indices: Range<u32>,
  /// Clusters of that range, counted in the model's indices.
  pub clusters: Vec<StaticMeshCluster>,
  /// Number of the flat colour drawn without textures.
  pub color_id: u16,
  pub material: Material,
}
