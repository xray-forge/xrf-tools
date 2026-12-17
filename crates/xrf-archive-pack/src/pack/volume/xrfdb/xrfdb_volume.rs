use xrf_archive::{XrfdbPayloadLocation, XrfdbVolumeWriter};
use xrf_error::XrfResult;

use crate::pack::volume::ArchiveSetVolume;
use crate::pack::volume::xrfdb::XrfdbEntry;

/// One `.xrfdb` volume while it is being written.
pub(crate) struct XrfdbVolume {
  writer: XrfdbVolumeWriter,
}

impl XrfdbVolume {
  pub(super) fn new(writer: XrfdbVolumeWriter) -> Self {
    Self { writer }
  }
}

impl ArchiveSetVolume for XrfdbVolume {
  type Entry = XrfdbEntry;
  type Location = XrfdbPayloadLocation;

  fn measure_with(&self, name: &str, entry: Option<&XrfdbEntry>) -> XrfResult<u64> {
    Ok(
      self
        .writer
        .get_closed_size_with(name, entry.map(XrfdbEntry::get_payload)),
    )
  }

  fn write_entry(&mut self, name: &str, entry: &XrfdbEntry) -> XrfResult<XrfdbPayloadLocation> {
    self.writer.write_entry(name, entry.get_payload())
  }

  fn write_alias(&mut self, name: &str, location: &XrfdbPayloadLocation) -> XrfResult {
    self.writer.write_alias(name, location)
  }

  fn close(self) -> XrfResult<u64> {
    self.writer.finish()
  }
}
