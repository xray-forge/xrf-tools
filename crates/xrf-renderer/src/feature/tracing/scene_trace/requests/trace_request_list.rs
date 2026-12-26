use crate::feature::tracing::scene_trace::requests::trace_request::TraceRequest;

/// Buffers of the rays a pass leaves to the scene pass each frame:
///
/// - The requests, with room for `capacity` and at least one workgroup's.
/// - The head: the request count, the scene pass's dispatch and the wait (`TraceRequest::HEAD_WORDS`).
/// - The dispatch copied out of the head.
/// - The wait copied out of the head at the frame's start, which spares the listing pass an atomic load in every pixel.
pub(crate) struct TraceRequestList {
  label: String,
  capacity: u32,
  pub requests: wgpu::Buffer,
  pub head: wgpu::Buffer,
  pub dispatch: wgpu::Buffer,
  pub wait: wgpu::Buffer,
}

impl TraceRequestList {
  pub(crate) fn new(device: &wgpu::Device, label: &str, capacity: u32) -> Self {
    let buffer = |suffix: &str, size: u64, usage: wgpu::BufferUsages| -> wgpu::Buffer {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(&format!("{label} {suffix}")),
        size,
        usage,
        mapped_at_creation: false,
      })
    };

    Self {
      label: label.to_string(),
      capacity,
      requests: Self::create_requests(device, label, capacity),
      head: buffer(
        "request head",
        (TraceRequest::HEAD_WORDS * size_of::<u32>()) as u64,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
      ),
      dispatch: buffer(
        "request dispatch",
        TraceRequest::DISPATCH_BYTES,
        wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST,
      ),
      wait: buffer(
        "request wait",
        size_of::<u32>() as u64,
        wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
      ),
    }
  }

  /// Returns the most requests it holds.
  pub(crate) fn get_capacity(&self) -> u32 {
    self.capacity
  }

  /// Recreates the requests when `capacity` differs from their room. A pass that does not trace asks for zero, which
  /// leaves only one workgroup's.
  pub(crate) fn fit(&mut self, device: &wgpu::Device, capacity: u32) {
    if capacity != self.capacity {
      self.capacity = capacity;
      self.requests = Self::create_requests(device, &self.label, capacity);
    }
  }

  /// Creates the buffer for `capacity` requests, at least one workgroup's and at most one binding's. A ray past its
  /// room is handled like one past a full list.
  fn create_requests(device: &wgpu::Device, label: &str, capacity: u32) -> wgpu::Buffer {
    let stride: u64 = size_of::<TraceRequest>() as u64;
    let most: u64 = device.limits().max_storage_buffer_binding_size / stride * stride;

    device.create_buffer(&wgpu::BufferDescriptor {
      label: Some(&format!("{label} requests")),
      size: (u64::from(capacity.max(TraceRequest::WORKGROUP)) * stride).min(most),
      usage: wgpu::BufferUsages::STORAGE,
      mapped_at_creation: false,
    })
  }
}
