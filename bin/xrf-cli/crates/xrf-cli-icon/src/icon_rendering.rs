use std::sync::Arc;

use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconRenderer, ModelFiles};
use xrf_job::ExecutionRequest;
use xrf_job::parallel::ThreadPool;
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_host::RendererLibraries;
use xrf_renderer_offscreen::OffscreenRenderer;
use xrf_streaming::LoadWorkers;

/// Renderer that a command draws its icons with; it stops on drop.
pub(crate) struct IconRendering {
  /// Declared before the renderer it is attached to, so it detaches before that stops.
  icons: IconRenderer,
  _renderer: OffscreenRenderer,
}

impl IconRendering {
  const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// Starts a renderer with the shader sources in `files`.
  ///
  /// It runs on its own thread pool, because the command's pool waits for each picture.
  ///
  /// # Errors
  ///
  /// Returns an error when the pool cannot start or a shader source cannot be read.
  pub(crate) fn start(files: &ModelFiles) -> XrfResult<Self> {
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);
    let renderer: OffscreenRenderer = OffscreenRenderer::new(
      LoadWorkers::new(pool),
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
    );

    renderer.override_shaders(files.get_search())?;

    Ok(Self {
      icons: IconRenderer::attach(
        renderer.get_queue().clone(),
        Arc::clone(renderer.get_world()),
        Self::VIEWPORT,
      ),
      _renderer: renderer,
    })
  }

  pub(crate) fn get_icons(&mut self) -> &mut IconRenderer {
    &mut self.icons
  }
}
