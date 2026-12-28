use serde::Serialize;
use xray_level::LevelGeomFile;
use xrf_collections::BTreeMap;

use crate::info::level_vertex_layout_report::LevelVertexLayoutReport;

/// Counts of one render geometry file.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelGeomReport {
  index_buffers: usize,
  slide_windows: usize,
  indices: u64,
  /// Distinct vertex declarations with their buffers and vertices, which add up to the file's totals.
  layouts: Vec<LevelVertexLayoutReport>,
}

impl LevelGeomReport {
  pub(crate) fn of(geometry: &LevelGeomFile) -> Self {
    let mut layouts: BTreeMap<(String, Option<u32>), (usize, u64)> = BTreeMap::new();

    for buffer in &geometry.vertex_buffers {
      let entry: &mut (usize, u64) = layouts
        .entry((LevelVertexLayoutReport::describe(buffer), buffer.get_vertex_size()))
        .or_default();

      entry.0 += 1;
      entry.1 += u64::from(buffer.vertex_count);
    }

    Self {
      index_buffers: geometry.index_buffers.len(),
      indices: geometry.index_buffers.iter().map(|it| u64::from(it.index_count)).sum(),
      layouts: layouts
        .into_iter()
        .map(|((declaration, stride), (buffers, vertices))| {
          LevelVertexLayoutReport::new(declaration, stride, buffers, vertices)
        })
        .collect(),
      slide_windows: geometry.slide_windows.len(),
    }
  }
}
