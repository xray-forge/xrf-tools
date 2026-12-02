use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_renderer::{RENDER_RESOURCES_SOURCE, RenderResources};

/// Renderer resources as shipped: `resources/renderer` in the application resources, or the renderer checkout in
/// development builds.
pub struct PackagedRenderResources {
  root: PathBuf,
}

impl PackagedRenderResources {
  /// Resources path inside a packaged application's resources.
  pub(crate) const PACKAGED: &'static str = "resources/renderer";

  pub fn locate(resource_dir: Option<&Path>) -> Self {
    let root: PathBuf = resource_dir
      .map(|dir| dir.join(Self::PACKAGED))
      .filter(|dir| dir.is_dir())
      .unwrap_or_else(|| PathBuf::from(RENDER_RESOURCES_SOURCE));

    log::info!("Renderer resources read from {}", root.display());

    Self { root }
  }
}

impl RenderResources for PackagedRenderResources {
  fn read_bundled(&self, path: &str) -> XrfResult<Vec<u8>> {
    let file: PathBuf = self.root.join(path);

    std::fs::read(&file).map_err(|error| {
      XrfError::new_io_error(
        format!("Renderer resources file '{}' cannot be read: {error}", file.display()),
        error.kind(),
      )
    })
  }

  fn locate_bundled(&self, path: &str) -> Option<PathBuf> {
    Some(self.root.join(path)).filter(|file| file.is_file())
  }
}
