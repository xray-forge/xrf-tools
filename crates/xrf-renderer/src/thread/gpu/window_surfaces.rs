use std::collections::HashMap;

use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::window::layer_pass::LayerPass;
use crate::window::render_window::RenderWindow;

/// Window surfaces kept from the starting GPU into the running one: each window's swapchain and the layer pass, whose
/// layout binds layer textures.
pub(crate) struct WindowSurfaces {
  /// Swapchain per window, by host key.
  pub swapchains: HashMap<u64, RenderWindow>,
  /// Native host interface drawn over a window.
  pub layer: LayerPass,
}

impl WindowSurfaces {
  /// Creates surfaces with no windows, drawing layers with pipelines from `source`.
  pub(crate) fn new(source: PipelineSource<'_>) -> Self {
    Self {
      swapchains: HashMap::new(),
      layer: LayerPass::new(source),
    }
  }

  /// Rebuilds the layer pipelines from a reloaded library.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    self.layer.refresh(source);
  }
}
