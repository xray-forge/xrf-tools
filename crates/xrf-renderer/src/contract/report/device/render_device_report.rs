use serde::{Deserialize, Serialize};

use crate::contract::settings::gpu::render_backend::RenderBackend;
use crate::contract::settings::gpu::render_dlss_availability::RenderDlssAvailability;

/// The GPU the renderer draws every viewport on, and what it can do: the same for each viewport, changing only as DLSS
/// finishes starting or as the renderer starts again on another GPU or graphics API.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderDeviceReport {
  /// The graphics API drawn with.
  pub backend: RenderBackend,
  /// The GPU drawn on.
  pub adapter: String,
  /// Whether it traces rays, by hardware ray query: what the reflections' and the water's tracing of what the screen
  /// misses needs.
  pub has_ray_queries: bool,
  /// Whether it upscales with DLSS, and what it lacks where it does not.
  pub dlss: RenderDlssAvailability,
  /// Whether it reconstructs rays with DLSS, and what it lacks where it does not.
  pub ray_reconstruction: RenderDlssAvailability,
}
