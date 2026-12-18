/// How a view's finished frame is presented apart from its window: its pass, size and format, and whether the view's
/// helpers are drawn over it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FinishedFrameOptions {
  /// The present pass's name, which the frame timings list.
  pub label: &'static str,
  pub size: (u32, u32),
  pub format: wgpu::TextureFormat,
  pub is_helped: bool,
}
