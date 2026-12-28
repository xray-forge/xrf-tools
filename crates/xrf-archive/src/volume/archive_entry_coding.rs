use std::fmt::{Display, Formatter, Result as FormatResult};

use serde::Serialize;

/// Storage of an entry's payload in its volume.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ArchiveEntryCoding {
  /// Uncompressed bytes.
  Raw,
  /// LZO1X of the whole payload, in a `.db` volume.
  Lzo,
  /// LZ4 blocks, each decompressed on its own, in an `.xrfdb` volume.
  Lz4,
  /// Unknown coding, by its number in the volume. The entry is listed, and reading it fails.
  Unknown(#[serde(skip)] u8),
}

impl Display for ArchiveEntryCoding {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    match self {
      Self::Raw => formatter.write_str("raw"),
      Self::Lzo => formatter.write_str("lzo"),
      Self::Lz4 => formatter.write_str("lz4"),
      Self::Unknown(code) => write!(formatter, "unknown coding {code}"),
    }
  }
}
