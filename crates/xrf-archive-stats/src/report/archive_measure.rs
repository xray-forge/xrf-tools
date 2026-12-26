use serde::Serialize;

/// Number of files and their unpacked size.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveMeasure {
  /// Files counted, directories excluded.
  pub files: u64,
  /// Unpacked bytes of those files.
  pub size_real: u64,
}

impl ArchiveMeasure {
  /// Adds a file of `size_real` bytes.
  pub fn add(&mut self, size_real: u64) {
    self.files += 1;
    self.size_real += size_real;
  }

  /// Returns the mean bytes per file, rounded down, or zero when nothing was counted.
  pub(crate) fn to_mean(self) -> u64 {
    self.size_real.checked_div(self.files).unwrap_or_default()
  }

  /// Returns whether nothing was counted.
  pub fn is_empty(&self) -> bool {
    self.files == 0
  }
}
