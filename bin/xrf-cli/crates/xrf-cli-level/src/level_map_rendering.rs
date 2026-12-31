use std::sync::Arc;

use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_job::ExecutionRequest;
use xrf_job::parallel::ThreadPool;
use xrf_level_map_renderer::{LevelMapLook, LevelMapRenderer};
use xrf_renderer_contract::RenderViewportId;
use xrf_renderer_host::RendererLibraries;
use xrf_renderer_offscreen::OffscreenRenderer;
use xrf_streaming::LoadWorkers;
use xrf_vfs::XraySearch;

/// Renderer that a command draws its level maps with; it stops on drop.
pub(crate) struct LevelMapRendering {
  /// Declared before the renderer it is attached to, so it detaches before that stops.
  maps: LevelMapRenderer,
  _renderer: OffscreenRenderer,
}

impl LevelMapRendering {
  const VIEWPORT: RenderViewportId = RenderViewportId(1);

  /// Starts a renderer with the shader sources `search` reaches and `workers` of its own, because the command's pool
  /// waits for each map.
  ///
  /// # Errors
  ///
  /// Returns an error when the pool cannot start or a shader source cannot be read.
  pub(crate) fn start(search: &XraySearch, workers: ExecutionRequest, look: LevelMapLook) -> XrfResult<Self> {
    let pool: Arc<ThreadPool> = Arc::new(workers.resolve().build_pool()?);
    let renderer: OffscreenRenderer = OffscreenRenderer::new(
      LoadWorkers::new(pool),
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
    );

    renderer.override_shaders(search)?;

    Ok(Self {
      maps: LevelMapRenderer::attach(
        renderer.get_queue().clone(),
        Arc::clone(renderer.get_world()),
        Self::VIEWPORT,
      )
      .with_look(look),
      _renderer: renderer,
    })
  }

  pub(crate) fn get_maps(&mut self) -> &mut LevelMapRenderer {
    &mut self.maps
  }
}
