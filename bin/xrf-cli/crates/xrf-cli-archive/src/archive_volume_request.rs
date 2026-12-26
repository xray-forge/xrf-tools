use std::path::PathBuf;

use xrf_archive_pack::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeExtension, ArchiveVolumeSettings};
use xrf_error::XrfResult;
use xrf_output::OutputOptions;

/// Volumes that a pack or a patch writes, as the volume flags describe them.
pub(crate) struct ArchiveVolumeRequest {
  pub dest: PathBuf,
  pub name: String,
  /// Named header entries merged over the default header, or `None` when none was named.
  pub header: Option<ArchivePackHeader>,
  pub is_stored: bool,
  /// Named extension, or `None` for the default.
  pub extension: Option<ArchiveVolumeExtension>,
  /// Volume cap in bytes, if one was named.
  pub max_volume_size: Option<u64>,
  pub is_oversized_allowed: bool,
  pub is_forced: bool,
}

impl ArchiveVolumeRequest {
  /// Applies the request over `settings`.
  ///
  /// # Errors
  ///
  /// Returns an error when the settings refuse the volume size.
  pub(crate) fn apply_to(&self, mut settings: ArchiveVolumeSettings) -> XrfResult<ArchiveVolumeSettings> {
    if let Some(header) = &self.header {
      settings.header = Some(header.clone());
    }

    if self.is_stored {
      settings.mode = ArchivePackMode::Store;
    }

    // The extension and the oversized flag go first, because `with_max_volume_size` takes its bounds from them.
    if let Some(extension) = self.extension {
      settings.volume_extension = extension;
    }

    settings = settings.with_oversized_volumes(self.is_oversized_allowed);

    match self.max_volume_size {
      Some(size) => settings.with_max_volume_size(size),
      None => Ok(settings),
    }
  }

  /// Warns about header entries the volumes will not store.
  pub(crate) fn warn_of_unstored_header(output: &OutputOptions, settings: &ArchiveVolumeSettings) {
    let keys: Vec<&str> = settings.list_unstored_header_keys();

    if !keys.is_empty() {
      xrf_output::warning!(
        output,
        "An .xrfdb volume records where it mounts and nothing else of the header, so these entries are left out: {}.",
        keys.join(", ")
      );
    }
  }
}
