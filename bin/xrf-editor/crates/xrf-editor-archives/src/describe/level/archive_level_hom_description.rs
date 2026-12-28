use serde::Serialize;
use xray_level::LevelHomFile;
use xrf_error::XrfResult;

use crate::describe::description::ArchiveBounds;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's occlusion mesh.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelHomDescription {
  pub version: u32,
  pub triangles: usize,
  /// Extent of the occluders, absent for an empty mesh.
  pub bounds: Option<ArchiveBounds>,
}

impl ArchiveLevelHomDescription {
  /// Reads the occlusion mesh of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read or is not an occlusion mesh.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelHomFile = LevelHomFile::read_from_bytes(source.read_bytes(name)?)?;

    Ok(Self {
      version: file.version,
      triangles: file.polygons.len(),
      bounds: ArchiveBounds::of_points(file.polygons.iter().flat_map(|polygon| &polygon.vertices)),
    })
  }
}
