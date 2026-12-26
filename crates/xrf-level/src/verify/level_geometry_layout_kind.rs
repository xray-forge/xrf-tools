use std::fmt::{Display, Formatter};

use serde::Serialize;

use crate::geom::buffers::level_geom_vertex_buffer::LevelGeomVertexBuffer;
use crate::geom::vertex::level_vertex_layout::LevelVertexLayout;

/// Kind of vertex declaration a visual's geometry is stored in.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LevelGeometryLayoutKind {
  /// Positions only, the fast path the engine draws depth and shadows from.
  PositionsOnly,
  Tree,
  Lightmapped,
  VertexLit,
  /// Declaration that cannot be read as a level vertex layout.
  Unreadable,
}

impl LevelGeometryLayoutKind {
  pub fn of(buffer: &LevelGeomVertexBuffer) -> Self {
    match LevelVertexLayout::of(buffer) {
      Ok(layout) if layout.is_fastpath() => Self::PositionsOnly,
      Ok(layout) if layout.is_tree() => Self::Tree,
      Ok(layout) if layout.is_lightmapped() => Self::Lightmapped,
      Ok(_) => Self::VertexLit,
      Err(_) => Self::Unreadable,
    }
  }
}

impl Display for LevelGeometryLayoutKind {
  /// Writes the kind as the console shows it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(match self {
      Self::PositionsOnly => "positions only",
      Self::Tree => "tree",
      Self::Lightmapped => "lightmapped",
      Self::VertexLit => "vertex lit",
      Self::Unreadable => "unreadable",
    })
  }
}
