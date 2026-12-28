use serde::Serialize;
use xray_level::LevelCformHeader;
use xrf_error::XrfResult;

use crate::describe::description::ArchiveBounds;
use crate::describe::source::{ArchiveDescribeSource, ArchiveEntryReader};

/// Description of a level's collision mesh, from its 36-byte header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelCollisionDescription {
  pub version: u32,
  pub vertices: u32,
  pub faces: u32,
  pub bounds: ArchiveBounds,
  pub size: u64,
}

impl ArchiveLevelCollisionDescription {
  /// Reads the header of the collision mesh of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be opened or is shorter than the header.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let mut reader: ArchiveEntryReader = source.open_entry(name)?;
    let size: u64 = reader.size();
    let header: LevelCformHeader = reader.read_leading()?;

    Ok(Self {
      version: header.version,
      vertices: header.vertex_count,
      faces: header.face_count,
      bounds: ArchiveBounds::of(&header.bounds),
      size,
    })
  }
}
