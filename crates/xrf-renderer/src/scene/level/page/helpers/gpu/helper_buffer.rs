use xrf_renderer_core::BufferInit;

/// Vertex buffer of a view's helper wires or icons, with its item count.
pub(crate) struct HelperBuffer {
  pub buffer: wgpu::Buffer,
  pub count: u32,
}

impl HelperBuffer {
  /// Creates a buffer of `items` named `label`, or `None` for no items.
  pub(crate) fn new<T: bytemuck::Pod>(device: &wgpu::Device, label: &str, items: &[T]) -> Option<Self> {
    (!items.is_empty()).then(|| Self {
      buffer: BufferInit::create(
        device,
        &wgpu::util::BufferInitDescriptor {
          label: Some(label),
          contents: bytemuck::cast_slice(items),
          usage: wgpu::BufferUsages::VERTEX,
        },
      ),
      count: items.len() as u32,
    })
  }
}
