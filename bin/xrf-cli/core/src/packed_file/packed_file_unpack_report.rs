use serde::Serialize;

use crate::reports::FileConversionReport;

/// What an `unpack` or `re-unpack` read and wrote, beside what its format says about the export
/// ([`PackedFileFormat::Unpacked`](crate::packed_file::PackedFileFormat::Unpacked)).
#[derive(Debug, Serialize)]
pub(crate) struct PackedFileUnpackReport<U> {
  #[serde(flatten)]
  conversion: FileConversionReport,
  #[serde(flatten)]
  unpacked: U,
}

impl<U: Serialize> PackedFileUnpackReport<U> {
  pub(crate) fn new(conversion: FileConversionReport, unpacked: U) -> Self {
    Self { conversion, unpacked }
  }
}
