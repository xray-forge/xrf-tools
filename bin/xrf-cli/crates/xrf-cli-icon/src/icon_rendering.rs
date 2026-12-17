use std::sync::Arc;

use xrf_directories::InstallLayout;
use xrf_error::XrfResult;
use xrf_icon_renderer::IconRenderer;
use xrf_job::ExecutionRequest;
use xrf_job::parallel::ThreadPool;
use xrf_renderer_contract::RenderWorkers;
use xrf_renderer_host::RendererLibraries;
use xrf_vfs::{XrayRoots, XraySearch, XrayVfsHost};

/// The files a command reads and the renderer drawing them.
pub(crate) struct IconRendering {
  pub roots: XrayRoots,
  pub search: XraySearch,
  vfs: Arc<XrayVfsHost>,
}

impl IconRendering {
  /// Opens the files of `roots`; no GPU is touched yet, so what they lack is told at once.
  ///
  /// # Errors
  ///
  /// Returns an error when the roots cannot be opened.
  pub(crate) fn open(roots: XrayRoots) -> XrfResult<Self> {
    let vfs: Arc<XrayVfsHost> = Arc::new(XrayVfsHost::default());

    Ok(Self {
      search: vfs.search(&roots)?,
      roots,
      vfs,
    })
  }

  /// Starts a renderer over the files, with the shader sources they hold. It works on a pool of its own: the command's
  /// waits for each picture.
  ///
  /// # Errors
  ///
  /// Returns an error when its pool cannot start or a shader source cannot be read.
  pub(crate) fn start_renderer(&self) -> XrfResult<IconRenderer> {
    let pool: Arc<ThreadPool> = Arc::new(ExecutionRequest::Auto.resolve().build_pool()?);
    let renderer: IconRenderer = IconRenderer::new(
      Arc::clone(&self.vfs),
      RenderWorkers::new(pool),
      Arc::new(RendererLibraries::new(InstallLayout::locate_executable())),
    );

    renderer.override_shaders(&self.search)?;

    Ok(renderer)
  }
}
