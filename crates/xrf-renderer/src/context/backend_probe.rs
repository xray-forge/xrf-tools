use xrf_renderer_contract::{RenderBackend, RenderBackendAvailability};

use crate::context::gpu_context::GpuContext;

/// Whether the renderer can draw with each backend on this machine, in `RenderBackend::ALL`'s order. Each probe starts
/// an instance and asks for an adapter, some tens of milliseconds, so it runs off the render thread and on demand.
pub fn probe_render_backends() -> Vec<RenderBackendAvailability> {
  RenderBackend::ALL.iter().copied().map(probe_render_backend).collect()
}

/// Whether the renderer can draw with `backend` on this machine, and on which GPUs: one backend's part of
/// `probe_render_backends`, run off the render thread and on demand as it is.
pub fn probe_render_backend(backend: RenderBackend) -> RenderBackendAvailability {
  GpuContext::probe(backend)
}
