use std::ops::Range;

use xrf_math::glam::Vec2;

use crate::cluster::navigation_cluster::NavigationCluster;
use crate::cluster::navigation_clusters::NavigationClusters;
use crate::mesh::navigation_link_kind::NavigationLinkKind;
use crate::mesh::navigation_mesh::NavigationMesh;
use crate::mesh::navigation_polygon::NavigationPolygon;
use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Groups the polygons of a mesh into clusters in their own order, so a mesh always gives the same ones.
pub(crate) struct ClusterBuilder<'a> {
  mesh: &'a NavigationMesh,
  /// Cluster of each polygon, [`Self::NONE`] until it has one.
  of_polygons: Vec<u32>,
  clusters: Vec<NavigationCluster>,
}

impl<'a> ClusterBuilder<'a> {
  /// Cluster of a polygon in none yet.
  const NONE: u32 = u32::MAX;

  pub(crate) fn new(mesh: &'a NavigationMesh) -> Self {
    Self {
      mesh,
      of_polygons: vec![Self::NONE; mesh.get_polygon_count()],
      clusters: Vec::new(),
    }
  }

  /// Builds the clusters and the ways between them.
  pub(crate) fn build(mut self) -> NavigationClusters {
    for (tile, ends) in (0..).zip(self.mesh.tile_starts.windows(2)) {
      for polygon in ends[0]..ends[1] {
        if self.of_polygons[polygon as usize] == Self::NONE {
          self.fill(tile, ends[0]..ends[1], polygon);
        }
      }
    }

    let mut ways: Vec<[u32; 2]> = self.find_ways();

    ways.sort_unstable();
    ways.dedup();

    NavigationClusters {
      way_starts: (0..=self.clusters.len() as u32)
        .map(|cluster| ways.partition_point(|[from, _]| *from < cluster) as u32)
        .collect(),
      ways: ways.into_iter().map(|[_, to]| to).collect(),
      of_polygons: self.of_polygons,
      clusters: self.clusters,
    }
  }

  /// Fills a new cluster of `tile`, which holds `polygons`, from polygon `first`.
  fn fill(&mut self, tile: u32, polygons: Range<u32>, first: u32) {
    let cluster: u32 = self.clusters.len() as u32;
    let mut open: Vec<u32> = vec![first];
    let (mut middle, mut whole): (Vec2, f32) = (Vec2::ZERO, 0.0);

    self.of_polygons[first as usize] = cluster;

    while let Some(index) = open.pop() {
      let polygon: NavigationPolygon<'_> = self.mesh.get_polygon(NavigationPolygonId::of_index(index));
      let corners: Vec2 = polygon.get_corners().map(|corner| Vec2::new(corner.x, corner.z)).sum();
      let area: f32 = polygon.get_area();

      middle += corners * (area / polygon.get_corners().len() as f32);
      whole += area;

      for portal in polygon.get_portals() {
        let to: u32 = portal.polygon.get_index() as u32;

        if polygons.contains(&to) && self.of_polygons[to as usize] == Self::NONE {
          self.of_polygons[to as usize] = cluster;
          open.push(to);
        }
      }
    }

    self.clusters.push(NavigationCluster {
      centre: middle / whole,
      tile,
    });
  }

  /// Returns the cluster each way leaves and the one it leads to, in any order.
  fn find_ways(&self) -> Vec<[u32; 2]> {
    let mut ways: Vec<[u32; 2]> = Vec::new();

    for id in self.mesh.get_polygon_ids() {
      let polygon: NavigationPolygon<'_> = self.mesh.get_polygon(id);
      let from: u32 = self.of_polygons[id.get_index()];
      let portals = polygon.get_portals().iter().map(|portal| portal.polygon);
      let drops = polygon
        .get_links()
        .iter()
        .filter(|link| link.kind == NavigationLinkKind::Drop)
        .map(|link| link.polygon);

      ways.extend(
        portals
          .chain(drops)
          .map(|to| [from, self.of_polygons[to.get_index()]])
          .filter(|[from, to]| from != to),
      );
    }

    ways
  }
}
