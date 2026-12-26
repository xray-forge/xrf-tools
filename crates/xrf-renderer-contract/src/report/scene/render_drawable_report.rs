use serde::{Deserialize, Serialize};

use crate::report::scene::render_drawable_kind::RenderDrawableKind;

/// Culling result of a drawable kind beside the static scene, on a recent frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderDrawableReport {
  pub kind: RenderDrawableKind,
  /// Instances the cull kept, read back a frame or more late; those past `capacity` were not drawn.
  pub drawn: u32,
  /// Most instances that the lists hold, 0 while the kind draws nothing.
  pub capacity: u32,
}
