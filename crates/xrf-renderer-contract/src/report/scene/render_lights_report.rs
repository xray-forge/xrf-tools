use serde::{Deserialize, Serialize};

use crate::report::frame::render_pool_use::RenderPoolUse;

/// Local lights of a level on the last counted frame.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderLightsReport {
  /// Lit lights in view.
  pub in_view: u32,
  /// Lights in view that are lit with shadows.
  pub shadowed: u32,
  /// Shadowed lights that draw light shafts.
  pub volumetric: u32,
  /// Lights in view beyond the most that a frame holds; the farthest are left out.
  pub excess: u32,
  /// Texels of the shadow atlas in use, out of all.
  pub atlas: RenderPoolUse,
  /// Clusters of the view reached by more lights than one holds, and the number of lights they left out in `dropped`.
  pub full_clusters: u32,
  pub dropped: u32,
}
