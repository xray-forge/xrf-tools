use serde::{Deserialize, Serialize};

use crate::settings::gpu::render_backend::RenderBackend;
use crate::settings::gpu::render_gpu_description::RenderGpuDescription;

/// Report on whether the renderer can draw with a backend on this machine.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderBackendAvailability {
  pub backend: RenderBackend,
  /// Hardware GPUs of the backend that have the features the renderer needs, the automatic choice first.
  ///
  /// Empty when the backend cannot draw.
  pub gpus: Vec<RenderGpuDescription>,
  /// Reason the backend cannot draw, or `None` when it can.
  pub reason: Option<String>,
  /// Whether `XRF_RENDER_BACKEND` names this backend, which overrides the settings' choice.
  pub is_forced: bool,
}
