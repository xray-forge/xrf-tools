use serde::Serialize;
use xray_sound::SoundEnvironmentFile;
use xrf_error::XrfResult;

use crate::describe::sound::archive_sound_environment::ArchiveSoundEnvironment;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the sound environment library.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSoundEnvironmentDescription {
  pub environments: Vec<ArchiveSoundEnvironment>,
}

impl ArchiveSoundEnvironmentDescription {
  /// Reads the sound environment library of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a sound environment library.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: SoundEnvironmentFile = SoundEnvironmentFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      environments: ArchiveSoundEnvironment::of_all(&file.environments),
    })
  }
}
