use serde::Serialize;
use xray_level::LevelPsStaticFile;
use xrf_error::XrfResult;

use crate::describe::level::ps_static::ArchiveLevelPsStaticEffect;
use crate::describe::source::ArchiveDescribeSource;

/// Description of the particle effects placed on a level.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelPsStaticDescription {
  pub version: u32,
  pub placements: usize,
  /// Number of placements that only some multiplayer modes load, never a single-player game.
  pub restricted: usize,
  /// Placed effects, grouped by name.
  pub effects: Vec<ArchiveLevelPsStaticEffect>,
}

impl ArchiveLevelPsStaticDescription {
  /// Reads the effect placements of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a list of effect placements.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelPsStaticFile = LevelPsStaticFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      placements: file.placements.len(),
      restricted: file.get_restricted_count(),
      effects: ArchiveLevelPsStaticEffect::of_all(&file.placements),
    })
  }
}
