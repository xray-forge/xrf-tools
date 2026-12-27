use std::time::Instant;

/// Staging buffer waiting in the pool since its last upload.
#[derive(Debug)]
pub(super) struct IdleStaging {
  pub(super) buffer: wgpu::Buffer,
  pub(super) since: Instant,
}
