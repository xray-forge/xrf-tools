use serde::{Deserialize, Serialize};
use xrf_archive::ArchiveVolumeFormat;

/// Extension of the written volumes, which decides their format and how the engine treats a missing header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveVolumeExtension {
  #[default]
  Db,
  /// Engine volume that the engine reads as unencrypted even without a header.
  Xdb,
  /// Volume of any size with every kind of file compressed, read only by these tools and the native game.
  Xrfdb,
}

impl ArchiveVolumeExtension {
  pub fn as_str(&self) -> &'static str {
    match self {
      Self::Db => "db",
      Self::Xdb => "xdb",
      Self::Xrfdb => "xrfdb",
    }
  }

  /// Returns the volume format of the extension.
  pub fn get_format(&self) -> ArchiveVolumeFormat {
    match self {
      Self::Db | Self::Xdb => ArchiveVolumeFormat::Db,
      Self::Xrfdb => ArchiveVolumeFormat::Xrfdb,
    }
  }
}
