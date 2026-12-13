use xrf_error::XrfResult;

use crate::file::save_summary::SaveSummary;
use crate::store::save_name::SaveName;
use crate::store::save_slot::SaveSlot;

/// One save in its directory, as a list of saves shows it: its slot, and its summary or why its front did not read.
#[derive(Debug)]
pub struct SaveListing {
  pub slot: SaveSlot,
  pub summary: XrfResult<SaveSummary>,
}

impl SaveListing {
  /// When it was written, in milliseconds since the Unix epoch; `None` for a save whose front did not read.
  pub fn get_written_unix_ms(&self) -> Option<u64> {
    self
      .summary
      .as_ref()
      .ok()
      .map(|summary| summary.header.moment.written_unix_ms)
  }

  /// The name it is shown and found by: its header's, or its slot where the header names none or does not read.
  pub fn get_name(&self) -> &str {
    match &self.summary {
      Ok(summary) if !summary.header.name.is_empty() => &summary.header.name,
      _ => self.slot.as_str(),
    }
  }

  /// Whether it is the save named `name`, by the name it is shown by, whatever the case.
  pub fn is_named(&self, name: &SaveName) -> bool {
    name.is_same(self.get_name())
  }
}
