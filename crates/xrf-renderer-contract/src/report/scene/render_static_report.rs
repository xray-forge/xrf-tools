use serde::{Deserialize, Serialize};

use crate::report::frame::render_pool_use::RenderPoolUse;

/// Pool use of a level's static draws, and the results of the camera's culling.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderStaticReport {
  /// Draw slots, one for each draw.
  pub slots: RenderPoolUse,
  /// Places of the static draws.
  pub places: RenderPoolUse,
  /// Rows that the instance cull tests, one for each place of a spawned model.
  pub rows: RenderPoolUse,
  /// Impostors of tree clumps.
  pub lods: RenderPoolUse,
  /// Clusters of the static draws.
  pub clusters: RenderPoolUse,
  /// Movable spawned objects, drawn every frame outside the scene caches.
  pub movable_objects: u32,
  /// Entries in the camera's visible list.
  pub surface_list: RenderPoolUse,
  /// Indirect draws that the camera's static batches issue a frame.
  pub commands: u32,
  /// Clusters the camera draws, and their triangles.
  pub kept_clusters: u32,
  pub kept_triangles: u32,
  /// Clusters inside the frustum but hidden behind the depth, and their triangles.
  pub occluded_clusters: u32,
  pub occluded_triangles: u32,
}
