use xray_archive::{DbPayloadLocation, DbVolumeWriter};
use xrf_error::XrfResult;

use crate::pack::volume::ArchiveSetVolume;
use crate::pack::volume::db::DbEntry;

/// One `.db` volume while it is being written.
pub(crate) struct DbVolume {
  writer: DbVolumeWriter,
}

impl DbVolume {
  pub(super) fn new(writer: DbVolumeWriter) -> Self {
    Self { writer }
  }
}

impl ArchiveSetVolume for DbVolume {
  type Entry = DbEntry;
  type Location = DbPayloadLocation;

  fn measure_with(&self, name: &str, entry: Option<&DbEntry>) -> XrfResult<u64> {
    self
      .writer
      .get_closed_size_with(name, entry.map(DbEntry::get_payload).as_ref())
  }

  fn write_entry(&mut self, name: &str, entry: &DbEntry) -> XrfResult<DbPayloadLocation> {
    self.writer.write_entry(name, &entry.get_payload())
  }

  fn write_alias(&mut self, name: &str, location: &DbPayloadLocation) -> XrfResult {
    self.writer.write_alias(name, location)
  }

  fn close(self) -> XrfResult<u64> {
    self.writer.finish()
  }
}
