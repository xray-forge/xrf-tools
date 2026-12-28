use std::path::Path;

use xray_archive::{ArchiveCompressor, DbVolumeWriter};
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeSettings};
use crate::pack::volume::ArchiveSetFormat;
use crate::pack::volume::db::{DbEntry, DbVolume};

/// Writes a set as `.db` volumes and holds the parts each of them repeats.
pub(crate) struct DbSetFormat {
  mode: ArchivePackMode,
  /// `[header]` text, stored as chunk 666 of every volume.
  header: Option<String>,
  /// Names of the directory rows, each ending in `\`. Every volume repeats them, so any one of them lists the whole
  /// tree.
  directories: Vec<String>,
}

impl DbSetFormat {
  /// Creates the format from the settings and the directories of the set.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a directory name or header the engine cannot read, and for a volume cap with no room
  /// for the repeated parts and one entry.
  pub(crate) fn new(settings: &ArchiveVolumeSettings, directories: &[String]) -> XrfResult<Self> {
    let format: Self = Self {
      mode: settings.mode,
      header: settings.header.as_ref().map(ArchivePackHeader::to_text),
      directories: directories.iter().map(|directory| format!("{directory}\\")).collect(),
    };

    // Every volume repeats these parts, so when they leave no room for an entry, another volume does not help. Checked
    // here, before a destination exists.
    let smallest: u64 =
      DbVolumeWriter::measure_rows(format.header.as_deref(), format.directories.iter().map(String::as_str))?
        + DbVolumeWriter::ROW_SIZE_MIN;

    if let Some(maximum) = settings.get_volume_cap()
      && smallest > maximum
    {
      return Err(XrfError::invalid(format!(
        "A volume of this archive needs {smallest} bytes for its chunk headers, header text and directory rows before \
         it can hold even one entry, past the configured maximum volume size of {maximum} bytes"
      )));
    }

    Ok(format)
  }
}

impl ArchiveSetFormat for DbSetFormat {
  /// Compressor with a large table, created for a worker's first compressed entry.
  type Encoder = Option<ArchiveCompressor>;
  type Entry = DbEntry;
  type Volume = DbVolume;

  fn encode(&self, encoder: &mut Self::Encoder, name: &str, contents: Vec<u8>) -> XrfResult<DbEntry> {
    DbEntry::encode(self.mode, encoder, name, contents)
  }

  fn create_volume(&self, path: &Path) -> XrfResult<DbVolume> {
    let mut writer: DbVolumeWriter = DbVolumeWriter::create(path, self.header.as_deref())?;

    for directory in &self.directories {
      writer.write_directory(directory)?;
    }

    Ok(DbVolume::new(writer))
  }
}

#[cfg(test)]
mod tests {
  use xray_archive::DbVolumeWriter;

  use super::DbSetFormat;
  use crate::pack::config::{ArchivePackHeader, ArchiveVolumeSettings};

  fn settings_of(max_volume_size: u64, header: Option<ArchivePackHeader>) -> ArchiveVolumeSettings {
    ArchiveVolumeSettings {
      header,
      max_volume_size: Some(max_volume_size),
      ..ArchiveVolumeSettings::default()
    }
  }

  #[test]
  fn a_cap_with_no_room_for_one_entry_is_refused_before_anything_is_written() {
    // Two chunk headers, for the data and the descriptor table, and the smallest row.
    let smallest: u64 = 8 + 8 + DbVolumeWriter::ROW_SIZE_MIN;

    assert!(
      DbSetFormat::new(&settings_of(smallest, None), &[]).is_ok(),
      "a cap of exactly {smallest} fits"
    );

    let error: String = DbSetFormat::new(&settings_of(smallest - 1, None), &[])
      .err()
      .expect("nothing fits")
      .to_string();

    assert!(error.contains(&smallest.to_string()), "{error}");
  }

  #[test]
  fn header_text_and_directory_rows_count_against_the_cap_in_every_volume() {
    let header: ArchivePackHeader = ArchivePackHeader::default();
    let smallest: u64 = 8 + 8 + DbVolumeWriter::ROW_SIZE_MIN;
    let headed: u64 = smallest + 8 + header.to_text().len() as u64;
    // Each row takes 18 bytes beside its name.
    let listed: u64 = smallest + 18 + "configs\\".len() as u64;

    assert!(DbSetFormat::new(&settings_of(headed, Some(header.clone())), &[]).is_ok());
    assert!(DbSetFormat::new(&settings_of(headed - 1, Some(header)), &[]).is_err());
    assert!(DbSetFormat::new(&settings_of(listed, None), &[String::from("configs")]).is_ok());
    assert!(DbSetFormat::new(&settings_of(listed - 1, None), &[String::from("configs")]).is_err());
  }
}
