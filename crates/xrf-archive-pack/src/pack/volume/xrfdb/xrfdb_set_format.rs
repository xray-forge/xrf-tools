use std::path::Path;

use xray_archive::ArchiveMetadata;
use xrf_archive::{XrfdbEncoder, XrfdbVolumeWriter};
use xrf_error::{XrfError, XrfResult};

use crate::pack::config::{ArchivePackHeader, ArchivePackMode, ArchiveVolumeSettings};
use crate::pack::volume::ArchiveSetFormat;
use crate::pack::volume::xrfdb::{XrfdbEntry, XrfdbVolume};

/// Writes a set as `.xrfdb` volumes and holds the parts each of them repeats.
pub(crate) struct XrfdbSetFormat {
  mode: ArchivePackMode,
  mount_prefix: String,
  /// Names of the directory rows every volume starts with, each ending in `\`.
  directories: Vec<String>,
}

impl XrfdbSetFormat {
  /// Creates the format from the settings and the directories of the set.
  ///
  /// # Errors
  ///
  /// Returns an invalid error for a volume cap that the repeated parts already fill.
  pub(crate) fn new(settings: &ArchiveVolumeSettings, directories: &[String]) -> XrfResult<Self> {
    let format: Self = Self {
      mode: settings.mode,
      mount_prefix: ArchiveMetadata::resolve_mount_prefix(
        settings.header.as_ref().and_then(ArchivePackHeader::find_entry_point),
      ),
      directories: directories.iter().map(|directory| format!("{directory}\\")).collect(),
    };
    let repeated: u64 =
      XrfdbVolumeWriter::measure_rows(&format.mount_prefix, format.directories.iter().map(String::as_str));

    if let Some(maximum) = settings.get_volume_cap()
      && repeated >= maximum
    {
      return Err(XrfError::invalid(format!(
        "A volume of this archive needs {repeated} bytes for its header and directory rows before it can hold even one \
         entry, which leaves none of the configured maximum volume size of {maximum} bytes"
      )));
    }

    Ok(format)
  }
}

impl ArchiveSetFormat for XrfdbSetFormat {
  /// Compressor tables, created for a worker's first compressed entry.
  type Encoder = Option<XrfdbEncoder>;
  type Entry = XrfdbEntry;
  type Volume = XrfdbVolume;

  fn encode(&self, encoder: &mut Self::Encoder, _name: &str, contents: Vec<u8>) -> XrfResult<XrfdbEntry> {
    Ok(XrfdbEntry::encode(self.mode, encoder, contents))
  }

  fn create_volume(&self, path: &Path) -> XrfResult<XrfdbVolume> {
    let mut writer: XrfdbVolumeWriter = XrfdbVolumeWriter::create(path, &self.mount_prefix)?;

    for directory in &self.directories {
      writer.write_directory(directory)?;
    }

    Ok(XrfdbVolume::new(writer))
  }
}

#[cfg(test)]
mod tests {
  use super::XrfdbSetFormat;
  use crate::pack::config::{ArchiveVolumeExtension, ArchiveVolumeSettings};

  #[test]
  fn refuses_a_cap_the_directory_rows_leave_no_room_in() {
    let directories: [String; 2] = [String::from("configs"), String::from("textures\\ui")];
    let mut settings: ArchiveVolumeSettings = ArchiveVolumeSettings {
      volume_extension: ArchiveVolumeExtension::Xrfdb,
      max_volume_size: None,
      ..Default::default()
    };

    assert!(XrfdbSetFormat::new(&settings, &directories).is_ok());

    // 48 bytes for the header, 9 for `gamedata\`, 4 for the block count, and 35 beside each name with its separator.
    let repeated: u64 = 48 + 9 + 4 + (35 + 8) + (35 + 12);

    settings.max_volume_size = Some(repeated + 1);
    assert!(XrfdbSetFormat::new(&settings, &directories).is_ok());

    settings.max_volume_size = Some(repeated);

    let error: String = XrfdbSetFormat::new(&settings, &directories)
      .err()
      .expect("nothing fits")
      .to_string();

    assert!(error.contains(&repeated.to_string()), "{error}");
  }
}
