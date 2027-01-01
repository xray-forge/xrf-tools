/// Hold on the visibility of a view's water, which is read back a frame or more late.
///
/// The water counts as visible from the start, until `HOLD_READS` reads in a row show none. Without reads the state
/// does not change.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct WaterVisibilityHold {
  /// Reads in a row without visible water.
  unseen_reads: u32,
}

impl WaterVisibilityHold {
  /// Reads in a row without visible water before it counts as hidden.
  ///
  /// A read arrives every two to four frames, so this is a few dozen frames, enough for water that passes behind plants
  /// and hills not to switch its tracing each time.
  pub(crate) const HOLD_READS: u32 = 10;

  /// Records visible water, or resets the hold to its start.
  pub(crate) fn see(&mut self) {
    self.unseen_reads = 0;
  }

  /// Records a read without visible water.
  pub(crate) fn see_nothing(&mut self) {
    self.unseen_reads = self.unseen_reads.saturating_add(1);
  }

  /// Returns whether the water counts as visible.
  pub(crate) fn is_visible(&self) -> bool {
    self.unseen_reads < Self::HOLD_READS
  }
}
