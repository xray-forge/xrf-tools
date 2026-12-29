use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// Entries of the visible list that each draw list may need: its clusters, once per place that draws them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct StaticListCapacities([u32; StaticBatch::LIST_COUNT]);

impl StaticListCapacities {
  /// Adds `clusters` to the draw list at index `list`.
  pub(crate) fn put(&mut self, list: usize, clusters: u32) {
    self.0[list] += clusters;
  }

  /// Adds another item's entries, list by list.
  pub(crate) fn add(&mut self, added: &Self) {
    for (total, added) in self.0.iter_mut().zip(added.0) {
      *total += added;
    }
  }

  /// Subtracts the entries of an item added before, list by list.
  pub(crate) fn remove(&mut self, removed: &Self) {
    for (total, removed) in self.0.iter_mut().zip(removed.0) {
      *total -= removed;
    }
  }

  /// Returns the entries of every draw list together.
  pub(crate) fn count_entries(&self) -> u64 {
    self.0.iter().copied().map(u64::from).sum()
  }

  /// Iterates over the entries of each draw list, in the lists' order.
  pub(crate) fn iter(&self) -> impl Iterator<Item = u32> {
    self.0.into_iter()
  }
}

impl Default for StaticListCapacities {
  fn default() -> Self {
    Self([0; StaticBatch::LIST_COUNT])
  }
}
