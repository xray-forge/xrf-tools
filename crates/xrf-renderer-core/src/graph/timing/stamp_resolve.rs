/// Copy of a frame's stamps from its query set to a buffer the CPU reads.
#[derive(Clone)]
pub(crate) struct StampResolve {
  pub queries: wgpu::QuerySet,
  /// Buffer the queries resolve into, which cannot itself be mapped.
  pub resolved: wgpu::Buffer,
  pub read: wgpu::Buffer,
  /// Number of stamps in the frame.
  pub count: u32,
}

impl StampResolve {
  pub(crate) fn record(&self, encoder: &mut wgpu::CommandEncoder) {
    encoder.resolve_query_set(&self.queries, 0..self.count, &self.resolved, 0);
    encoder.copy_buffer_to_buffer(
      &self.resolved,
      0,
      &self.read,
      0,
      u64::from(self.count) * u64::from(wgpu::QUERY_SIZE),
    );
  }
}
