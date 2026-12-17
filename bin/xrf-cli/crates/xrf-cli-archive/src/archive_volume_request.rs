use std::path::PathBuf;

use xrf_archive_pack::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeExtension, ArchiveVolumeSettings};
use xrf_error::XrfResult;
use xrf_output::OutputOptions;

/// The volumes a pack or a patch was asked to write: where, under what name and header, how stored, how large, and
/// whether a set already there may be replaced.
pub(crate) struct ArchiveVolumeRequest {
  pub dest: PathBuf,
  pub name: String,
  /// The header entries named, merged over the default header, or none where none was named.
  pub header: Option<ArchivePackHeader>,
  pub is_stored: bool,
  /// The extension named, or none for the default.
  pub extension: Option<ArchiveVolumeExtension>,
  /// The volume cap in bytes, where one was named.
  pub max_volume_size: Option<u64>,
  pub is_oversized_allowed: bool,
  pub is_forced: bool,
}

impl ArchiveVolumeRequest {
  /// `settings` with what this request names applied over them, the same for a pack and a patch.
  ///
  /// # Errors
  ///
  /// Returns an error for a volume size the settings refuse.
  pub(crate) fn apply_to(&self, mut settings: ArchiveVolumeSettings) -> XrfResult<ArchiveVolumeSettings> {
    if let Some(header) = &self.header {
      settings.header = Some(header.clone());
    }

    if self.is_stored {
      settings.mode = ArchivePackMode::Store;
    }

    // Both before the size they decide the bounds of, which is the order `with_max_volume_size` reads them in.
    if let Some(extension) = self.extension {
      settings.volume_extension = extension;
    }

    settings = settings.with_oversized_volumes(self.is_oversized_allowed);

    match self.max_volume_size {
      Some(size) => settings.with_max_volume_size(size),
      None => Ok(settings),
    }
  }

  /// Says which entries of the header the volumes will not hold, where there are any.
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
