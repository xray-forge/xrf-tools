use serde::Serialize;
use xray_level::LevelSndStaticFile;
use xrf_error::XrfResult;

use crate::describe::level::snd_static::ArchiveLevelSndStaticSound;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the sounds placed on a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelSndStaticDescription {
  /// Number of sounds that play only at certain hours of the day.
  pub scheduled: usize,
  pub sounds: Vec<ArchiveLevelSndStaticSound>,
}

impl ArchiveLevelSndStaticDescription {
  /// Reads the placed sounds of an entry and resolves their files.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a list of placed sounds.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelSndStaticFile = LevelSndStaticFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      scheduled: file.get_scheduled_count(),
      sounds: ArchiveLevelSndStaticSound::of_all(source, &file.sounds),
    })
  }
}
