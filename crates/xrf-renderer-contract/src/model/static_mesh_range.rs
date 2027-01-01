use std::ops::Range;

use crate::model::static_mesh_cluster::StaticMeshCluster;

/// Triangles of a geometry that are drawn together, cut into clusters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StaticMeshRange {
  /// Their range in the geometry's indices.
  pub indices: Range<u32>,
  /// Clusters that cover the range in order.
  pub clusters: Vec<StaticMeshCluster>,
}
