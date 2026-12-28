use std::path::Path;

use xrf_error::XrfResult;

use crate::db_volume_entry::DbVolumeEntry;
use crate::db_volume_reader::DbVolumeReader;

/// One `.db` or `.xdb` volume, without its payloads.
#[derive(Clone, Debug)]
pub struct DbVolume {
  /// `[header] entry_point` as recorded, or `None` for a volume without metadata.
  pub entry_point: Option<String>,
  /// Rows of the name table in its order. Of two rows with one name, the engine keeps the later.
  pub entries: Vec<DbVolumeEntry>,
}

impl DbVolume {
  /// Reads the metadata and name table of the volume at `path`.
  ///
  /// A compressed name table without metadata is deciphered with the keys of Shadow of Chornobyl, except in an `.xdb`.
  /// A malformed volume is always an error and never a panic.
  ///
  /// # Errors
  ///
  /// Returns an error when the file cannot be read, declares sizes past its end, lacks or repeats its name table or
  /// metadata chunk, names no entry point in its metadata, or has a name table that does not decode.
  pub fn read_from_path(path: impl AsRef<Path>) -> XrfResult<Self> {
    DbVolumeReader::open(path.as_ref())?.read()
  }
}
