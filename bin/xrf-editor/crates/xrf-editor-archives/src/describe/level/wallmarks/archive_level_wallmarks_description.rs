use serde::Serialize;
use xray_level::LevelWallmarksFile;
use xrf_error::XrfResult;

use crate::describe::level::wallmarks::ArchiveLevelWallmarkSlot;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's baked decals.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelWallmarksDescription {
  pub slots: Vec<ArchiveLevelWallmarkSlot>,
  pub marks: usize,
  /// Number of vertices in all decals.
  pub vertices: usize,
}

impl ArchiveLevelWallmarksDescription {
  /// Reads the baked decals of an entry and resolves their textures.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not a decal list.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelWallmarksFile = LevelWallmarksFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      marks: file.get_marks_count(),
      vertices: file.get_vertices_count(),
      slots: ArchiveLevelWallmarkSlot::of_all(source, &file.slots),
    })
  }
}
