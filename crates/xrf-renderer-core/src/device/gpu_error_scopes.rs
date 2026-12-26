/// Catches validation and out-of-memory errors of GPU calls made on this thread between `push` and `pop`.
///
/// An uncaught error is only logged, or ends the process on a device without a handler. Either way the requested object
/// is left invalid.
#[must_use = "what the GPU refused is known only once popped"]
pub struct GpuErrorScopes {
  // When never popped, the fields drop in this order: the last pushed scope first, as wgpu requires.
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

  /// Closes the scopes and returns the first error, a validation error before one of memory.
  ///
  /// A lost device returns `None`; it reports its loss separately.
  pub fn pop(self) -> Option<wgpu::Error> {
    let validation: Option<wgpu::Error> = pollster::block_on(self.validation.pop());
    let out_of_memory: Option<wgpu::Error> = pollster::block_on(self.out_of_memory.pop());

    validation.or(out_of_memory)
  }
}
