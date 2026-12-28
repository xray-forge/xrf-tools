use crate::mesh::navigation_polygon_id::NavigationPolygonId;

/// Entries of a mesh's list, each with the polygon it belongs to, gathered in any order.
pub(crate) struct PolygonEntries<T> {
  entries: Vec<(NavigationPolygonId, T)>,
}

impl<T> PolygonEntries<T> {
  /// Creates an empty list.
  pub(crate) const fn new() -> Self {
    Self { entries: vec![] }
  }

  /// Adds an entry of `polygon`.
  pub(crate) fn add(&mut self, polygon: NavigationPolygonId, entry: T) {
    self.entries.push((polygon, entry));
  }

  /// Sorts the entries by polygon. Those of one polygon keep the order they were added in.
  pub(crate) fn sort(&mut self) {
    self.entries.sort_by_key(|(polygon, _)| *polygon);
  }

  /// Returns the place of the first entry of `polygon` or a later one. The entries have to be sorted.
  pub(crate) fn get_start(&self, polygon: usize) -> u32 {
    self.entries.partition_point(|(owner, _)| owner.get_index() < polygon) as u32
  }

  /// Returns the entries without their polygons.
  pub(crate) fn into_entries(self) -> Vec<T> {
    self.entries.into_iter().map(|(_, entry)| entry).collect()
  }
}
