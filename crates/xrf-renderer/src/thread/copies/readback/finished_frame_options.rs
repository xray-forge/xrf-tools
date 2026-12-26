/// Options for presenting a view's finished frame apart from its window: pass name, size, format, and whether helpers
/// are drawn over it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FinishedFrameOptions {
  /// Name of the present pass in the frame timings.
  pub label: &'static str,
  pub size: (u32, u32),
  pub format: wgpu::TextureFormat,
  pub is_helped: bool,
}
