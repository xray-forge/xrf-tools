/// The copy of a frame's stamps out of its query set, to where the CPU reads them.
#[derive(Clone)]
pub(crate) struct StampResolve {
  pub queries: wgpu::QuerySet,
  /// The buffer the queries resolve to, which cannot be mapped itself.
  pub resolved: wgpu::Buffer,
  pub read: wgpu::Buffer,
  /// The frame's stamps.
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
