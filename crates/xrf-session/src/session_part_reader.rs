use crate::session_part_id::SessionPartId;
use crate::session_parts::SessionParts;

/// A reader running that names `dependencies`: a part's build or record, or a declared read. Each transient part among
/// them stays held until the last reader naming it ends.
pub(crate) struct SessionPartReader<'a> {
  pub(crate) parts: &'a SessionParts,
  pub(crate) dependencies: &'static [SessionPartId],
}

impl Drop for SessionPartReader<'_> {
  fn drop(&mut self) {
    self.parts.end_reading(self.dependencies);
  }
}
