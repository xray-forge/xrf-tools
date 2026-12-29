use xrf_collections::HashMap;

use crate::pass::build::pipeline_source::PipelineSource;
use crate::viewport::ui_overlay::ui_overlay_pass::UiOverlayPass;
use crate::window::render_window::RenderWindow;

/// Window swapchains and the UI overlay pass, whose layout binds the overlays' textures; kept from the starting GPU
/// into the running one.
pub(crate) struct WindowSurfaces {
  /// Swapchain of each window, by host key.
  pub swapchains: HashMap<u64, RenderWindow>,
  /// Pass that draws a native host's interface over a window.
  pub ui_overlay: UiOverlayPass,
}

impl WindowSurfaces {
  /// Creates surfaces without windows, with UI overlay pipelines built from `source`.
  pub(crate) fn new(source: PipelineSource<'_>) -> Self {
    Self {
      swapchains: HashMap::new(),
      ui_overlay: UiOverlayPass::new(source),
    }
  }

  /// Returns the surface of the low-latency window, whose frames are paced, or `None` without one.
  pub(crate) fn get_low_latency_surface(&self) -> Option<&wgpu::Surface<'static>> {
    self.swapchains.values().find_map(RenderWindow::get_low_latency_surface)
  }

  /// Returns whether the low-latency window's swapchain was replaced since the last call.
  pub(crate) fn take_new_low_latency_swapchain(&self) -> bool {
    self
      .swapchains
      .values()
      .any(RenderWindow::take_new_low_latency_swapchain)
  }

  /// Rebuilds the UI overlay pipelines after a shader reload.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    self.ui_overlay.refresh(source);
  }
}
