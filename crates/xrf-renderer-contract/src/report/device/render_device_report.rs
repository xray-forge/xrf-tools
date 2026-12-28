use serde::{Deserialize, Serialize};

use crate::settings::gpu::render_backend::RenderBackend;
use crate::settings::gpu::render_dlss_availability::RenderDlssAvailability;

/// GPU that every viewport is drawn on, and its capabilities.
///
/// It changes only when DLSS finishes starting, or when the renderer restarts on another GPU or graphics API.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderDeviceReport {
  /// Graphics API in use.
  pub backend: RenderBackend,
  /// Name of the GPU.
  pub adapter: String,
  /// Driver and its version as the API reports them, for example `NVIDIA 617.14`; `None` when it reports neither.
  pub driver: Option<String>,
  /// Whether it traces rays by hardware ray query, which traced reflections need.
  pub has_ray_queries: bool,
  /// Availability of DLSS super resolution.
  pub dlss: RenderDlssAvailability,
  /// Availability of DLSS ray reconstruction.
  pub ray_reconstruction: RenderDlssAvailability,
}
