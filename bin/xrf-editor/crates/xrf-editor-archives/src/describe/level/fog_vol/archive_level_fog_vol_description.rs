use serde::Serialize;
use xray_level::LevelFogVolFile;
use xrf_error::XrfResult;

use crate::describe::level::fog_vol::ArchiveLevelFogVolume;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's volumetric fog.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelFogVolDescription {
  pub version: u16,
  pub volumes: Vec<ArchiveLevelFogVolume>,
  /// Number of obstacles in all fog volumes.
  pub obstacles: usize,
}

impl ArchiveLevelFogVolDescription {
  /// Reads the fog volumes of an entry and resolves their profiles.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a list of fog volumes.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelFogVolFile = LevelFogVolFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      obstacles: file.get_obstacles_count(),
      volumes: ArchiveLevelFogVolume::of_all(source, &file.volumes),
    })
  }
}
