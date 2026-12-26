use xrf_archive::ArchiveFileDescriptor;

/// Entry a breakdown measures.
pub trait ArchiveStatisticsEntry {
  /// Returns the engine path, backslash separated.
  fn get_name(&self) -> &str;

  /// Returns the unpacked size in bytes.
  fn get_size_real(&self) -> u64;

  /// Returns the stored size in bytes, or `None` when the source records none.
  fn get_size_compressed(&self) -> Option<u64> {
    None
  }

  /// Returns whether this entry names a directory rather than a file.
  fn is_directory(&self) -> bool {
    false
  }
}

impl ArchiveStatisticsEntry for ArchiveFileDescriptor {
  fn get_name(&self) -> &str {
    &self.name
  }

  fn get_size_real(&self) -> u64 {
    self.size_real
  }

  fn get_size_compressed(&self) -> Option<u64> {
    Some(self.size_compressed)
  }

  fn is_directory(&self) -> bool {
    self.is_directory
  }
}
