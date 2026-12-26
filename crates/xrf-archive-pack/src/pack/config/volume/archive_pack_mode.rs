use serde::{Deserialize, Serialize};

/// Storage mode of file payloads.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArchivePackMode {
  /// Compresses a file where that saves enough: in a `.db` volume only files the engine expects compressed, in an
  /// `.xrfdb` one any file.
  #[default]
  Compress,
  /// Stores every file as read, like the `-store` flag of xrCompress.
  Store,
}
