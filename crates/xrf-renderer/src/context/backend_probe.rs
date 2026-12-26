use xrf_renderer_contract::{RenderBackend, RenderBackendAvailability};

use crate::context::gpu_context::GpuContext;

/// Probes every backend, in the order of `RenderBackend::ALL`, for whether the renderer can draw with it on this
/// machine.
///
/// Each probe starts an instance and requests an adapter, which takes tens of milliseconds, so call it off the render
/// thread and only on demand.
pub fn probe_render_backends() -> Vec<RenderBackendAvailability> {
  RenderBackend::ALL.iter().copied().map(probe_render_backend).collect()
}

/// Probes one backend for whether the renderer can draw with it on this machine, and on which GPUs.
///
/// It is as slow as one step of [`probe_render_backends`], so call it off the render thread and only on demand.
pub fn probe_render_backend(backend: RenderBackend) -> RenderBackendAvailability {
  GpuContext::probe(backend)
}
