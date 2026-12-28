use serde::{Deserialize, Serialize};

use crate::geom::window::level_geom_slide_window::LevelGeomSlideWindow;

/// Chain of detail levels of one progressive mesh, usually a tree, `FSlideWindowItem` (`xrCore/FMesh.hpp`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGeomSlideWindowItem {
  /// Four words the loader reads into `FSlideWindowItem::reserved` and never uses.
  pub reserved: [u32; 4],
  /// Detail levels, finest first.
  pub windows: Vec<LevelGeomSlideWindow>,
}

impl LevelGeomSlideWindowItem {
  /// Bytes of a record's fixed head, before its detail levels.
  pub const HEADER_SIZE: u64 = 4 * 4 + 4;
}
