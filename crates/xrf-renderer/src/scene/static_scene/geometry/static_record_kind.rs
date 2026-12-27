use xrf_renderer_core::Span;

use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;

/// Kind of record a scene item keeps in the static scene's span buffers, besides its vertices and indices.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum StaticRecordKind {
  Cluster,
  ClusterSphere,
  Slot,
  Place,
  Impostor,
  ImpostorCorner,
  Skin,
  TraceDensity,
}

impl StaticRecordKind {
  /// Returns the range an item holds for its records, or `None` when it has none.
  pub(crate) fn find_span(self, spans: &StaticSpans) -> Option<&Span> {
    match self {
      Self::Cluster | Self::ClusterSphere => spans.clusters.as_ref(),
      Self::Slot => spans.slots.as_ref(),
      Self::Place => spans.places.as_ref(),
      Self::Impostor | Self::ImpostorCorner => spans.impostors.as_ref(),
      Self::Skin => spans.skins.as_ref(),
      Self::TraceDensity => spans.trace_densities.as_ref(),
    }
  }

  /// Returns the lane of the span buffer that holds the records.
  pub(crate) fn get_lane(self) -> usize {
    match self {
      Self::ClusterSphere => StaticGeometry::CLUSTER_SPHERES,
      Self::ImpostorCorner => StaticGeometry::IMPOSTOR_CORNERS,
      Self::Cluster | Self::Slot | Self::Place | Self::Impostor | Self::Skin | Self::TraceDensity => 0,
    }
  }
}
