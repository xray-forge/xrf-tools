use std::io::{BufWriter, Write};
use std::path::Path;

use xrf_archive::{ArchiveCompressor, CHUNK_ID_DATA, CHUNK_ID_METADATA};
use xrf_chunk::FormatWidth;
use xrf_error::XrfResult;
use xrf_fs::File;

use crate::pack::config::{ArchivePackMode, ArchiveVolumeSettings};
use crate::pack::volume::ArchiveSetFormat;
use crate::pack::volume::db::{ArchiveDescriptorTable, ArchiveVolumeLayout, DbEntry, DbVolume};

/// Writes a set as `.db` volumes, with what each of them repeats.
pub(crate) struct DbSetFormat {
  mode: ArchivePackMode,
  layout: ArchiveVolumeLayout,
  /// The directory rows every volume opens its table with, which lets any single volume list the whole tree.
  directories: ArchiveDescriptorTable,
}

impl DbSetFormat {
  /// Measures what every volume repeats.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a directory name the engine cannot read, a header it cannot read, and a volume cap
  /// those parts already fill.
  pub(crate) fn new(settings: &ArchiveVolumeSettings, directories: &[String]) -> XrfResult<Self> {
    let directories: ArchiveDescriptorTable = ArchiveDescriptorTable::of_directories(directories)?;

    Ok(Self {
      mode: settings.mode,
      layout: ArchiveVolumeLayout::new(settings, &directories)?,
      directories,
    })
  }
}

impl ArchiveSetFormat for DbSetFormat {
  /// The compressor, a large zeroed table, built on a worker's first text.
  type Encoder = Option<ArchiveCompressor>;
  type Entry = DbEntry;
  type Volume = DbVolume;

  fn encode(&self, encoder: &mut Self::Encoder, name: &str, contents: Vec<u8>) -> XrfResult<DbEntry> {
    DbEntry::encode(self.mode, encoder, name, contents)
  }

  fn create_volume(&self, path: &Path) -> XrfResult<DbVolume> {
    let mut file: BufWriter<File> = BufWriter::new(File::create(path)?);

    if let Some(header) = self.layout.get_header() {
      file.write_all(&CHUNK_ID_METADATA.to_le_bytes())?;
      file.write_all(&u32::narrow(header.len(), "archive header chunk")?.to_le_bytes())?;
      file.write_all(header)?;
    }

    // The data chunk's size is only known once every payload is in, so leave room and patch it later.
    file.write_all(&CHUNK_ID_DATA.to_le_bytes())?;
    file.write_all(&0u32.to_le_bytes())?;

    Ok(DbVolume::new(file, &self.layout, self.directories.clone()))
  }
}
