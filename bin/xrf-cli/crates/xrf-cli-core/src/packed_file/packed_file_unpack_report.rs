use serde::Serialize;

use crate::reports::FileConversionReport;

/// Report of an `unpack` or `re-unpack`: the conversion and the format's extra data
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
