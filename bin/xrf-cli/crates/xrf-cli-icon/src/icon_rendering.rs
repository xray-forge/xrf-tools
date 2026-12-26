use std::sync::Arc;

use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_icon_renderer::{ModelFiles, OffscreenRenderer};
use xrf_job::ExecutionRequest;
use xrf_job::parallel::ThreadPool;
use xrf_renderer_host::RendererLibraries;
use xrf_streaming::LoadWorkers;

/// Renderer that a command draws its icons with.
pub(crate) struct IconRendering;

impl IconRendering {
  /// Starts a renderer with the shader sources in `files`.
  ///
  /// It runs on its own thread pool, because the command's pool waits for each picture.
  ///
  /// # Errors
  ///
  /// Returns an error when the pool cannot start or a shader source cannot be read.
  pub(crate) fn start(files: &ModelFiles) -> XrfResult<OffscreenRenderer> {
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);
    let renderer: OffscreenRenderer = OffscreenRenderer::new(
      LoadWorkers::new(pool),
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
    );

    renderer.override_shaders(files.get_search())?;

    Ok(renderer)
  }
}
