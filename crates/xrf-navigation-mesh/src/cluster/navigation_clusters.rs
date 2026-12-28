use crate::cluster::navigation_cluster::NavigationCluster;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Clusters of a mesh and the ways between them, over which long routes are searched (HPA*'s abstract graph, Unreal's
/// hierarchical navigation graph).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct NavigationClusters {
  /// Cluster of each polygon.
  pub(super) of_polygons: Vec<u32>,
  pub(super) clusters: Vec<NavigationCluster>,
  /// Start of each cluster's run in `ways`, and the end of the last run.
  pub(super) way_starts: Vec<u32>,
  /// Clusters a portal or a drop leads to, sorted, each once.
  pub(super) ways: Vec<u32>,
}

impl NavigationClusters {
  /// Returns the cluster of polygon `id`.
  pub(crate) fn get_cluster_of(&self, id: NavigationPolygonId) -> u32 {
    self.of_polygons[id.get_index()]
  }

  /// Returns cluster `index`.
  pub(crate) fn get(&self, index: u32) -> &NavigationCluster {
    &self.clusters[index as usize]
  }

  /// Returns the clusters that cluster `index` leads to.
  pub(crate) fn get_ways(&self, index: u32) -> &[u32] {
    let index: usize = index as usize;

    &self.ways[self.way_starts[index] as usize..self.way_starts[index + 1] as usize]
  }

  /// Returns the size of the lists in bytes.
  pub(crate) fn get_size(&self) -> usize {
    size_of_val(self.of_polygons.as_slice())
      + size_of_val(self.clusters.as_slice())
      + size_of_val(self.way_starts.as_slice())
      + size_of_val(self.ways.as_slice())
  }
}
