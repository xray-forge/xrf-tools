use std::collections::BTreeMap;

use crate::build::polygon_entries::PolygonEntries;
use crate::heightfield::walkable_heightfield::WalkableHeightfield;
use crate::mesh::navigation_portal::NavigationPortal;
use crate::seam::seam_edge::SeamEdge;
use crate::seam::seam_end::SeamEnd;
use crate::seam::seam_place::SeamPlace;

/// Open edges on the sides of tiles, waiting for the tile beside them.
#[derive(Debug, Default)]
pub(crate) struct TileSeams {
  edges: BTreeMap<SeamPlace, Vec<SeamEdge>>,
}

impl TileSeams {
  /// Adds an open edge to the side it lies on.
  pub(crate) fn add(&mut self, place: SeamPlace, edge: SeamEdge) {
    self.edges.entry(place).or_default().push(edge);
  }

  /// Adds a portal for each stretch two polygons of neighbouring tiles share.
  pub(crate) fn join(&self, heightfield: &WalkableHeightfield, portals: &mut PolygonEntries<NavigationPortal>) {
    for (place, edges) in &self.edges {
      for edge in edges {
        // Polygons of the two tiles go round the other way, so their edges run against each other.
        for other in edges.iter().filter(|other| other.is_rising != edge.is_rising) {
          if let Some(portal) = Self::join_edges(heightfield, *place, edge, other) {
            portals.add(edge.polygon, portal);
          }
        }
      }
    }
  }

  /// Returns the portal from `edge` to `other`, `None` when no step leads across.
  fn join_edges(
    heightfield: &WalkableHeightfield,
    place: SeamPlace,
    edge: &SeamEdge,
    other: &SeamEdge,
  ) -> Option<NavigationPortal> {
    let low: SeamEnd = if edge.low.along >= other.low.along {
      edge.low
    } else {
      other.low
    };
    let high: SeamEnd = if edge.high.along <= other.high.along {
      edge.high
    } else {
      other.high
    };
    let direction: usize = place.get_direction(edge.is_rising);
    // Floors over each other share the seam, and only the cells' own links tell which of them meet.
    let is_open: bool = (low.along..high.along).any(|along| {
      edge
        .get_cell(along)
        .zip(other.get_cell(along))
        .is_some_and(|(from, to)| heightfield.get_step(from, direction) == Some(to))
    });
    let (right, left): (SeamEnd, SeamEnd) = if edge.is_rising { (low, high) } else { (high, low) };

    is_open.then_some(NavigationPortal {
      polygon: other.polygon,
      left: left.vertex,
      right: right.vertex,
    })
  }
}
