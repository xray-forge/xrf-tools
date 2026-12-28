use crate::alloc::span_growth::SpanGrowth;
use crate::alloc::span_lane::SpanLane;
use crate::alloc::upload_context::UploadContext;

/// Larger buffers a span buffer needs (`SpanBuffer::plan_reserve`), which any thread can make.
///
/// The driver takes milliseconds to make a level's largest buffers, so a loader thread makes them.
#[derive(Debug)]
pub struct SpanGrowthPlan {
  pub(super) lanes: Vec<SpanLane>,
  pub(super) usage: wgpu::BufferUsages,
  pub(super) capacity: u32,
}

impl SpanGrowthPlan {
  /// Makes the buffers on a loader thread, each once no other loader makes a resource.
  pub fn make(&self, uploads: &UploadContext) -> SpanGrowth {
    self.make_with(|descriptor| uploads.create_buffer(descriptor))
  }

  pub(super) fn make_with(&self, create: impl Fn(&wgpu::BufferDescriptor<'_>) -> wgpu::Buffer) -> SpanGrowth {
    SpanGrowth {
      capacity: self.capacity,
      buffers: self
        .lanes
        .iter()
        .map(|lane| create(&lane.describe(self.usage, self.capacity)))
        .collect(),
    }
  }
}
