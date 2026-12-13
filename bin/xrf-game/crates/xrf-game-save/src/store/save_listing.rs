use xrf_error::XrfResult;

use crate::file::save_summary::SaveSummary;
use crate::store::save_name::SaveName;

/// One save in its directory, as a list of saves shows it: its summary, or why its front did not read.
#[derive(Debug)]
pub struct SaveListing {
  pub name: SaveName,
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
}
