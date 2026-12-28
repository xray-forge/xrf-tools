use serde::Serialize;
use xray_level::LevelGameFile;
use xrf_error::XrfResult;

use crate::describe::level::game::ArchiveLevelGameSpawn;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's game data.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelGameDescription {
  /// Respawn points, grouped by kind.
  pub spawns: Vec<ArchiveLevelGameSpawn>,
  pub rpoints: usize,
  pub ways: usize,
  /// Number of points in all patrol paths.
  pub way_points: usize,
  /// Number of patrol paths without points.
  pub empty_ways: usize,
}

impl ArchiveLevelGameDescription {
  /// Reads the game data of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not level game data.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelGameFile = LevelGameFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      spawns: ArchiveLevelGameSpawn::of_all(&file.rpoints),
      rpoints: file.rpoints.len(),
      ways: file.ways.len(),
      way_points: file.get_way_points_count(),
      empty_ways: file.ways.iter().filter(|way| way.points.is_empty()).count(),
    })
  }
}
