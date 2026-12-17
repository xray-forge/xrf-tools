use std::sync::Arc;

use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_icon_renderer::{ModelFiles, OffscreenRenderer};
use xrf_job::ExecutionRequest;
use xrf_job::parallel::ThreadPool;
use xrf_renderer_contract::RenderWorkers;
use xrf_renderer_host::RendererLibraries;

/// The renderer a command draws its icons with.
pub(crate) struct IconRendering;

impl IconRendering {
  /// Starts a renderer with the shader sources `files` hold. It works on a pool of its own: the command's waits for
  /// each picture.
  ///
  /// # Errors
  ///
  /// Returns an error when its pool cannot start or a shader source cannot be read.
  pub(crate) fn start(files: &ModelFiles) -> XrfResult<OffscreenRenderer> {
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);
    let renderer: OffscreenRenderer = OffscreenRenderer::new(
      RenderWorkers::new(pool),
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
    );

    renderer.override_shaders(files.get_search())?;

    Ok(renderer)
  }
}
