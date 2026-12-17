use std::fmt::{Display, Formatter, Result as FormatResult};

use serde::Serialize;

/// How an entry's payload is stored in its volume.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ArchiveEntryCoding {
  /// As the file is.
  Raw,
  /// LZO1X, compressed whole: a `.db` entry that shrank.
  Lzo,
  /// LZ4 blocks, each decompressed alone: an `.xrfdb` entry that shrank.
  Lz4,
  /// A coding these tools do not know, by its number in the volume. The entry is listed and refused once it is read.
  Unknown(#[serde(skip)] u8),
}

impl ArchiveEntryCoding {
  /// The coding of a `.db` entry, which records none: its sizes differ where it is compressed and are equal where it is
  /// not.
  pub(crate) fn of_db_sizes(size_compressed: u64, size_real: u64) -> Self {
    if size_compressed == size_real {
      Self::Raw
    } else {
      Self::Lzo
    }
  }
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
