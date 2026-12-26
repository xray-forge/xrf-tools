//! Payload source of a packing run.

use xrf_error::XrfResult;
use xrf_vfs::XraySearch;

use crate::pack::source::{ArchivePackEntry, ArchivePackOrigin};

/// Source of every payload of one run.
pub(crate) enum ArchivePackPayloads<'a> {
  /// Host filesystem, read at each entry's path.
  Host,
  /// Mounted search, read by each entry's engine name.
  Mounted(&'a XraySearch),
}

impl ArchivePackPayloads<'_> {
  /// Reads the bytes of one entry.
  ///
  /// # Errors
  ///
  /// Returns the read error of the host file or mounted entry, and an internal error when the entry's origin does not
  /// match this source.
  pub(crate) fn read(&self, entry: &ArchivePackEntry) -> XrfResult<Vec<u8>> {
    match (self, &entry.origin) {
      (Self::Host, ArchivePackOrigin::Host(path)) => Ok(xrf_fs::read(path)?),
      (Self::Mounted(search), ArchivePackOrigin::Mounted) => search.read(&entry.name),
      _ => Err(xrf_error::XrfError::internal(format!(
        "Packing entry '{}' came from a source this run does not read from",
        entry.name
      ))),
    }
  }

  /// Returns the size of an entry in bytes without reading its payload, or `None` when it is unknown.
  pub(crate) fn read_size(&self, entry: &ArchivePackEntry) -> Option<u64> {
    match (self, &entry.origin) {
      (Self::Host, ArchivePackOrigin::Host(path)) => xrf_fs::metadata(path).ok().map(|metadata| metadata.len()),
      (Self::Mounted(search), ArchivePackOrigin::Mounted) => search.read_size(&entry.name),
      _ => None,
    }
  }
}
