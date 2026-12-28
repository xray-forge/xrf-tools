use serde::Serialize;
use xray_level::LevelAiHeader;
use xrf_error::XrfResult;

use crate::describe::description::ArchiveBounds;
use crate::describe::source::{ArchiveDescribeSource, ArchiveEntryReader};

/// Description of a level's navigation grid, from its 56-byte header.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelAiDescription {
  pub version: u32,
  pub nodes: u32,
  /// Distance between nodes on the ground plane, in metres.
  pub node_size: f32,
  /// Height one node spans, which decides whether a step is walkable.
  pub node_height: f32,
  pub bounds: ArchiveBounds,
  /// Guid of the grid, which a spawn set built against it stores as its graph guid.
  pub guid: String,
  pub size: u64,
}

impl ArchiveLevelAiDescription {
  /// Reads the header of the navigation grid of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be opened or is shorter than the header.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let mut reader: ArchiveEntryReader = source.open_entry(name)?;
    let size: u64 = reader.size();
    let header: LevelAiHeader = reader.read_leading()?;

    Ok(Self {
      version: header.version,
      nodes: header.count,
      node_size: header.size,
      node_height: header.size_y,
      bounds: ArchiveBounds::of(&header.bounds),
      guid: header.guid.to_string(),
      size,
    })
  }
}
