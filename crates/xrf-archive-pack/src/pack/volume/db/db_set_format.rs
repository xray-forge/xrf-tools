use std::path::Path;

use xrf_archive::{ArchiveCompressor, DbVolumeWriter};
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeSettings};
use crate::pack::volume::ArchiveSetFormat;
use crate::pack::volume::db::{DbEntry, DbVolume};

/// Writes a set as `.db` volumes, with what each of them repeats.
pub(crate) struct DbSetFormat {
  mode: ArchivePackMode,
  /// `[header]` text as chunk 666 carries it in every volume.
  header: Option<String>,
  /// Names of the directory rows every volume opens its table with, each closed by a `\`, which lets any single volume
  /// list the whole tree.
  directories: Vec<String>,
}

impl DbSetFormat {
  /// Measures what every volume repeats.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a directory name the engine cannot read, a header it cannot read, and a volume cap
  /// those parts already fill.
  pub(crate) fn new(settings: &ArchiveVolumeSettings, directories: &[String]) -> XrfResult<Self> {
    let format: Self = Self {
      mode: settings.mode,
      header: settings.header.as_ref().map(ArchivePackHeader::to_text),
      directories: directories.iter().map(|directory| format!("{directory}\\")).collect(),
    };

    // Splitting is what answers a full volume, and it cannot answer this: every volume of the set opens with the same
    // repeated parts, so if they leave no room for one entry, the next volume has none either. Refused before a
    // destination exists, so the failure names the configuration rather than whichever file happened to arrive first.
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
  /// The compressor, a large zeroed table, built on a worker's first text.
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
  use xrf_archive::DbVolumeWriter;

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
    // Two chunk headers, for the data and the descriptor table, and the cheapest row.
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
    // 18 beside each name, with its separator.
    let listed: u64 = smallest + 18 + "configs\\".len() as u64;

    assert!(DbSetFormat::new(&settings_of(headed, Some(header.clone())), &[]).is_ok());
    assert!(DbSetFormat::new(&settings_of(headed - 1, Some(header)), &[]).is_err());
    assert!(DbSetFormat::new(&settings_of(listed, None), &[String::from("configs")]).is_ok());
    assert!(DbSetFormat::new(&settings_of(listed - 1, None), &[String::from("configs")]).is_err());
  }
}
