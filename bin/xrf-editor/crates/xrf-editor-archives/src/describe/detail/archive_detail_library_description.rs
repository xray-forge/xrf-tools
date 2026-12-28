use serde::Serialize;
use xray_level::{DetailModel, LevelDetailsFile};
use xrf_error::XrfResult;

use crate::describe::detail::archive_detail_entry::ArchiveDetailEntry;
use crate::describe::detail::archive_detail_model::ArchiveDetailModel;
use crate::describe::source::ArchiveDescribeSource;

/// Description of a level's detail layer.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveDetailLibraryDescription {
  pub version: u32,
  pub size_x: u32,
  pub size_z: u32,
  /// Number of grid cells, `size_x * size_z`.
  pub slots: u64,
  /// Number of cells that plant at least one object.
  pub planted_slots: u64,
  /// Extent of the grid along each axis, in metres.
  pub covers_x: f32,
  pub covers_z: f32,
  /// Detail objects, in file order.
  pub entries: Vec<ArchiveDetailEntry>,
}

impl ArchiveDetailLibraryDescription {
  /// Reads the detail layer of an entry and resolves its textures in the browsed subject.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be read, has an unsupported version, or holds a grid that contradicts its
  /// header.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str) -> XrfResult<Self> {
    let file: LevelDetailsFile = LevelDetailsFile::read_from_bytes(source.read_bytes(name)?)?;
    let (covers_x, covers_z): (f32, f32) = file.get_covered_meters();
    let usage: Vec<u64> = file.get_object_usage();

    Ok(Self {
      version: file.header.version,
      size_x: file.header.size_x,
      size_z: file.header.size_z,
      slots: file.get_slots_count(),
      planted_slots: file.get_planted_slots_count(),
      covers_x,
      covers_z,
      entries: file
        .objects
        .iter()
        .enumerate()
        .map(|(index, model): (usize, &DetailModel)| ArchiveDetailEntry {
          index: index as u32,
          planted_corners: usage.get(index).copied().unwrap_or_default(),
          model: ArchiveDetailModel::of(source, model),
        })
        .collect(),
    })
  }
}
