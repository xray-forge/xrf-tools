use serde::Serialize;
use xray_level::LevelGeomVertexBuffer;

/// One vertex declaration and the share of the level's geometry stored in it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LevelVertexLayoutReport {
  declaration: String,
  /// Bytes per vertex, absent when the declaration names a type `D3DDECLTYPE` does not define.
  stride: Option<u32>,
  buffers: usize,
  vertices: u64,
}

impl LevelVertexLayoutReport {
  pub(crate) fn new(declaration: String, stride: Option<u32>, buffers: usize, vertices: u64) -> Self {
    Self {
      declaration,
      stride,
      buffers,
      vertices,
    }
  }

  /// Formats a declaration as one line, equal for buffers that share a layout.
  pub(crate) fn describe(buffer: &LevelGeomVertexBuffer) -> String {
    buffer
      .declaration
      .iter()
      .map(|element| {
        format!(
          "{}{}:{}",
          element.get_usage_name(),
          element.usage_index,
          element.get_kind_name()
        )
      })
      .collect::<Vec<_>>()
      .join(" | ")
  }
}
