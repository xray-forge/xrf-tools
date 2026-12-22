/// Catches what the GPU refuses of the calls made on this thread between `push` and `pop`, for want of memory or as
/// invalid. Uncaught, a refusal is only logged, or ends the process on a device without a handler for it, and what was
/// asked for is left invalid.
#[must_use = "what the GPU refused is known only once popped"]
pub struct GpuErrorScopes {
  // Dropped in this order where never popped: the last pushed first, as wgpu asks.
  validation: wgpu::ErrorScopeGuard,
  out_of_memory: wgpu::ErrorScopeGuard,
}

impl GpuErrorScopes {
  pub fn push(device: &wgpu::Device) -> Self {
    let out_of_memory: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let validation: wgpu::ErrorScopeGuard = device.push_error_scope(wgpu::ErrorFilter::Validation);

    Self {
      validation,
      out_of_memory,
    }
  }

  /// The first thing refused, invalid calls before those out of memory. None on a lost device, which reports its loss
  /// apart.
  pub fn pop(self) -> Option<wgpu::Error> {
    let validation: Option<wgpu::Error> = pollster::block_on(self.validation.pop());
    let out_of_memory: Option<wgpu::Error> = pollster::block_on(self.out_of_memory.pop());

    validation.or(out_of_memory)
  }
}
