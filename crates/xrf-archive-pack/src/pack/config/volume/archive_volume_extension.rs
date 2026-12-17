use serde::{Deserialize, Serialize};
use xrf_archive::ArchiveVolumeFormat;

/// Extension the produced volumes carry, which decides their format and how the engine treats a missing header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchiveVolumeExtension {
  #[default]
  Db,
  /// A `.db` volume the engine reads as plain without a header.
  Xdb,
  /// Compressed throughout and of any size, which only these tools and the native game read.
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

  /// How the volumes are laid out inside.
  pub fn get_format(&self) -> ArchiveVolumeFormat {
    match self {
      Self::Db | Self::Xdb => ArchiveVolumeFormat::Db,
      Self::Xrfdb => ArchiveVolumeFormat::Xrfdb,
    }
  }
}
