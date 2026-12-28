use crate::mesh::navigation_polygon_id::NavigationPolygonId;
use crate::seam::seam_end::SeamEnd;

/// Polygon's edge on the side of its tile.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SeamEdge {
  pub(crate) polygon: NavigationPolygonId,
  /// End further back along the seam, and the one further ahead.
  pub(crate) low: SeamEnd,
  pub(crate) high: SeamEnd,
  /// Whether the edge runs from its low end to its high one, counter-clockwise round the polygon.
  pub(crate) is_rising: bool,
  /// Cells of the level along the polygon's side of the edge, from its low end on. `None` where it has none.
  pub(crate) cells: Vec<Option<u32>>,
}

impl SeamEdge {
  /// Creates the edge of `polygon` between two ends, given counter-clockwise round it. `cells` go from the low end on.
  pub(crate) fn new(polygon: NavigationPolygonId, [start, end]: [SeamEnd; 2], cells: Vec<Option<u32>>) -> Self {
    let is_rising: bool = start.along < end.along;
    let (low, high): (SeamEnd, SeamEnd) = if is_rising { (start, end) } else { (end, start) };

    Self {
      polygon,
      low,
      high,
      is_rising,
      cells,
    }
  }

  /// Returns the cell at a column or row along the seam.
  pub(crate) fn get_cell(&self, along: u32) -> Option<u32> {
    *self.cells.get(along.checked_sub(self.low.along)? as usize)?
  }
}
