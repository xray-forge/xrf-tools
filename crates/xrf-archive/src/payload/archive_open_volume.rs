use std::path::Path;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::File;

use crate::payload::archive_located_entry::ArchiveLocatedEntry;
use crate::volume::{ArchiveBlockTable, ArchiveDescriptor, ArchiveFileDescriptor};

/// One open volume, with the length every entry of it is bounded by.
pub(super) struct ArchiveOpenVolume {
  file: File,
  size: u64,
}

impl ArchiveOpenVolume {
  pub(super) fn open(path: &Path) -> XrfResult<Self> {
    let file: File = File::open(path)?;
    let size: u64 = file.metadata()?.len();

    Ok(Self { file, size })
  }

  /// Locates an entry only after its stored byte range is proven to fit this volume.
  pub(super) fn locate<'a>(
    &'a self,
    volume: &'a ArchiveDescriptor,
    blocks: &'a ArchiveBlockTable,
    descriptor: &'a ArchiveFileDescriptor,
  ) -> XrfResult<ArchiveLocatedEntry<'a>> {
    let is_within: bool = descriptor
      .offset
      .checked_add(descriptor.size_compressed)
      .is_some_and(|end| end <= self.size);

    if !is_within {
      return Err(XrfError::invalid(format!(
        "entry '{}' declares {} bytes at {}, beyond its volume's {}-byte end",
        descriptor.name, descriptor.size_compressed, descriptor.offset, self.size
      )));
    }

    Ok(ArchiveLocatedEntry {
      file: &self.file,
      volume,
      blocks,
      descriptor,
    })
  }
}
