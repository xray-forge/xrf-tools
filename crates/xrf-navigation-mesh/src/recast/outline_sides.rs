use xrf_collections::HashMap;

use crate::recast::outline_side::OutlineSide;

/// Sides of a tile's outlines, with the region beyond each and the polygon that took it.
///
/// Recast joins two polygons whose edges touch and whose corners round to one height. That leads through a wall between
/// two cells, and shuts a way whose corners round apart. The outlines know which region a step leads to.
#[derive(Debug, Default)]
pub(crate) struct OutlineSides {
  beyond: HashMap<OutlineSide, u16>,
  polygons: HashMap<OutlineSide, u32>,
}

impl OutlineSides {
  /// Region beyond a wall.
  pub(crate) const NO_REGION: u16 = 0;

  /// Adds a side that `region` lies beyond.
  pub(crate) fn add(&mut self, side: OutlineSide, region: u16) {
    self.beyond.insert(side, region);
  }

  /// Names the polygon a side became an edge of. An edge that is no side of an outline is left out.
  pub(crate) fn set_polygon(&mut self, side: OutlineSide, polygon: u32) {
    if self.beyond.contains_key(&side) {
      self.polygons.insert(side, polygon);
    }
  }

  /// Returns the region beyond an edge, `None` when it is no side of an outline.
  pub(crate) fn get_region_beyond(&self, side: OutlineSide) -> Option<u16> {
    self.beyond.get(&side).copied()
  }

  /// Returns the polygon of `region` on the far side of an edge.
  pub(crate) fn get_polygon_beyond(&self, side: OutlineSide, region: u16) -> Option<u32> {
    self.polygons.get(&side.with_region(region)).copied()
  }
}
