use xrf_error::XrfResult;

use crate::file::save_summary::SaveSummary;
use crate::store::save_name::SaveName;
use crate::store::save_slot::SaveSlot;

/// Entry in a list of saves: a slot, with the save's summary or the error that kept its front from reading.
#[derive(Debug)]
pub struct SaveListing {
  pub slot: SaveSlot,
  pub summary: XrfResult<SaveSummary>,
}

impl SaveListing {
  /// Returns the time of writing, in milliseconds since the Unix epoch, or `None` when the front did not read.
  pub fn get_written_unix_ms(&self) -> Option<u64> {
    self
      .summary
      .as_ref()
      .ok()
      .map(|summary| summary.header.moment.written_unix_ms)
  }

  /// Returns the displayed name: the header's, or the slot when the header has none or does not read.
  pub fn get_name(&self) -> &str {
    match &self.summary {
      Ok(summary) if !summary.header.name.is_empty() => &summary.header.name,
      _ => self.slot.as_str(),
    }
  }

  /// Returns whether the displayed name is `name`, ignoring case.
  pub fn is_named(&self, name: &SaveName) -> bool {
    name.is_same(self.get_name())
  }
}
