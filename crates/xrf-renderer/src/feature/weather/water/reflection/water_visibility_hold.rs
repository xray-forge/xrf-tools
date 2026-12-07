/// Whether a view's water counts as seen, from what frames read back a frame or more late say of it: seen from the
/// start, and until `HOLD_READS` reads in a row show none of it. Without reads it stays as it stands.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct WaterVisibilityHold {
  /// Reads in a row that showed no water, since the latest that showed any or since the hold started.
  unseen_reads: u32,
}

impl WaterVisibilityHold {
  /// Reads in a row showing no water before the water counts as unseen: a read comes back every two to four frames,
  /// so a few dozen frames, long enough that water passing in and out of sight behind plants and hills does not switch
  /// what it draws each time.
  pub(crate) const HOLD_READS: u32 = 10;

  /// A frame read back showed water, or the water is to count as seen from now on as at the start.
  pub(crate) fn see(&mut self) {
    self.unseen_reads = 0;
  }

  /// A frame read back showed none of the water.
  pub(crate) fn see_nothing(&mut self) {
    self.unseen_reads = self.unseen_reads.saturating_add(1);
  }

  /// Whether the water counts as seen.
  pub(crate) fn is_visible(&self) -> bool {
    self.unseen_reads < Self::HOLD_READS
  }
}
