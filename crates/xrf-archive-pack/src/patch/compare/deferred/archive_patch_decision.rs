/// Result of comparing one pending pair.
pub(crate) struct ArchivePatchDecision {
  pub(crate) is_alike: bool,
  pub(crate) is_payload_read: bool,
}

impl ArchivePatchDecision {
  /// Returns the decision for a pair a cancelled run never read: unchanged.
  pub(crate) const fn cancelled() -> Self {
    Self {
      is_alike: true,
      is_payload_read: false,
    }
  }
}
