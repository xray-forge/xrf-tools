/// Larger buffers made for a span buffer (`SpanGrowthPlan`), one a lane, for it to adopt.
#[derive(Debug)]
pub struct SpanGrowth {
  pub(super) capacity: u32,
  pub(super) buffers: Vec<wgpu::Buffer>,
}
