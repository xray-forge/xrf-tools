use serde::Serialize;
use xray_level::LevelGeomFile;
use xrf_error::XrfResult;

use crate::describe::level::geom::ArchiveLevelGeomLayout;
use crate::describe::source::{ArchiveDescribeSource, ArchiveEntryReader};

/// Description of a level's render geometry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLevelGeomDescription {
  /// Whether this is `level.geomX`, the geometry the renderer draws at a distance.
  pub is_detail: bool,
  pub vertex_buffers: usize,
  pub index_buffers: usize,
  pub vertices: u64,
  pub indices: u64,
  /// Number of triangles in the index buffers, read as triangle lists.
  pub triangles: u64,
  /// Number of progressive meshes, which lose detail with distance; `level.geomX` has none.
  pub progressive_meshes: usize,
  /// Number of detail levels of all progressive meshes.
  pub detail_levels: usize,
  /// Vertex layouts of the buffers, grouped.
  pub layouts: Vec<ArchiveLevelGeomLayout>,
  pub size: u64,
}

impl ArchiveLevelGeomDescription {
  /// Reads the render geometry of an entry.
  ///
  /// # Errors
  ///
  /// Returns an error when the entry cannot be opened or is not render geometry.
  pub fn read(source: &ArchiveDescribeSource<'_>, name: &str, is_detail: bool) -> XrfResult<Self> {
    let mut reader: ArchiveEntryReader = source.open_entry(name)?;
    let size: u64 = reader.size();
    let file: LevelGeomFile = reader.read_container()?;

    Ok(Self {
      is_detail,
      vertex_buffers: file.vertex_buffers.len(),
      index_buffers: file.index_buffers.len(),
      vertices: file.get_vertices_count(),
      indices: file.get_indices_count(),
      triangles: file.get_triangles_count(),
      progressive_meshes: file.slide_windows.len(),
      detail_levels: file.get_detail_levels_count(),
      layouts: ArchiveLevelGeomLayout::of_all(&file.vertex_buffers),
      size,
    })
  }
}
