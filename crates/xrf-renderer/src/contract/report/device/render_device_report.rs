use serde::{Deserialize, Serialize};
use xrf_dlss::Dlss;

use crate::context::gpu_context::GpuContext;
use crate::context::gpu_requirements::can_trace;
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

impl RenderDeviceReport {
  /// Creates the report of `context` with `dlss` as started; DLSS is reported absent while it is still starting.
  pub(crate) fn of(context: &GpuContext, dlss: Option<&Dlss>) -> Self {
    let (dlss, ray_reconstruction): (RenderDlssAvailability, RenderDlssAvailability) = Self::get_dlss(dlss);

    Self {
      backend: context.backend,
      adapter: context.adapter_name.clone(),
      has_ray_queries: can_trace(&context.device),
      dlss,
      ray_reconstruction,
    }
  }

  /// Whether this is the report `of` would make of `context` with `dlss`, compared without making one.
  pub(crate) fn is_of(&self, context: &GpuContext, dlss: Option<&Dlss>) -> bool {
    self.backend == context.backend
      && self.adapter == context.adapter_name
      && self.has_ray_queries == can_trace(&context.device)
      && (self.dlss, self.ray_reconstruction) == Self::get_dlss(dlss)
  }

  /// DLSS's upscaling and ray reconstruction availability, with `dlss` as started.
  fn get_dlss(dlss: Option<&Dlss>) -> (RenderDlssAvailability, RenderDlssAvailability) {
    match (Dlss::IS_BUILT, dlss) {
      (false, _) => (RenderDlssAvailability::Unbuilt, RenderDlssAvailability::Unbuilt),
      (true, Some(dlss)) => (
        RenderDlssAvailability::Available,
        if dlss.has_ray_reconstruction() {
          RenderDlssAvailability::Available
        } else {
          RenderDlssAvailability::Unsupported
        },
      ),
      (true, None) => (RenderDlssAvailability::Unsupported, RenderDlssAvailability::Unsupported),
    }
  }
}
