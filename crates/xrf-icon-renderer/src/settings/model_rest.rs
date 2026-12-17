use std::sync::Arc;

use xrf_math::{Aabb, Vector3d};
use xrf_ogf::OgfHeaderChunk;
use xrf_vfs::{XrayLogicalPath, XraySearch};

/// How an item's model rests where the item lies in the world, which its shape tells: nothing in its file does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ModelRest {
  /// On its back, its front up.
  #[default]
  Lying,
  /// Upright, its front to the side.
  Standing,
}

impl ModelRest {
  /// The least share of its longer side a standing model is high. A suit folded on its back stays under two thirds and
  /// a helmet on its back under a half; a helmet standing is over three quarters, and a figure higher than it is wide.
  const STANDING_HEIGHT: f32 = 0.7;

  /// How a model filling `bounds` rests, in the engine's space: its `y` up.
  pub fn of_bounds(bounds: &Aabb) -> Self {
    let size: Vector3d = &bounds.max - &bounds.min;

    if size.y >= size.x.max(size.z) * Self::STANDING_HEIGHT {
      Self::Standing
    } else {
      Self::Lying
    }
  }

  /// How the model `search` finds at `path` rests, by the bounds its header gives; lying where there is none to read,
  /// which drawing it then reports.
  pub fn find(path: &XrayLogicalPath, search: &XraySearch) -> Self {
    let header: Option<Arc<OgfHeaderChunk>> = search
      .find(path.as_str())
      .ok()
      .flatten()
      .and_then(|asset| search.read_parsed(&asset, OgfHeaderChunk::read_from_bytes).ok());

    header
      .map(|header| Self::of_bounds(&header.bounding_box))
      .unwrap_or_default()
  }
}
