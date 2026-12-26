use crate::session_part_id::SessionPartId;
use crate::session_parts::SessionParts;

/// Guard of a running reader: a part's build or record, or a declared read.
///
/// Each transient part among `dependencies` stays held until the last guard naming it drops.
pub(crate) struct SessionPartReader<'a> {
  pub(crate) parts: &'a SessionParts,
  pub(crate) dependencies: &'static [SessionPartId],
}

impl Drop for SessionPartReader<'_> {
  fn drop(&mut self) {
    self.parts.end_reading(self.dependencies);
  }
}
