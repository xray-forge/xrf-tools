use serde::{Deserialize, Serialize};

/// How file payloads are stored in the archive.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchivePackMode {
  /// Compress what it pays for and store the rest: in a `.db` volume only what the engine expects compressed, in an
  /// `.xrfdb` one any file.
  #[default]
  Compress,
  /// Store everything, the `-store` flag of xrCompress.
  Store,
}
