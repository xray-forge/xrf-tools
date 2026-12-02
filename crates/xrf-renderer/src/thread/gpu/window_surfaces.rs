use std::collections::HashMap;

use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::window::ui_overlay_pass::UiOverlayPass;
use crate::window::render_window::RenderWindow;

/// Window surfaces kept from the starting GPU into the running one: each window's swapchain and the UI overlay pass,
/// whose layout binds UI overlay textures.
pub(crate) struct WindowSurfaces {
  /// Swapchain per window, by host key.
  pub swapchains: HashMap<u64, RenderWindow>,
  /// Native host interface drawn over a window.
  pub ui_overlay: UiOverlayPass,
}

impl WindowSurfaces {
  /// Creates surfaces with no windows, drawing UI overlays with pipelines from `source`.
  pub(crate) fn new(source: PipelineSource<'_>) -> Self {
    Self {
      swapchains: HashMap::new(),
      ui_overlay: UiOverlayPass::new(source),
    }
  }

  /// Rebuilds the UI overlay pipelines from a reloaded library.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    self.ui_overlay.refresh(source);
  }
}
