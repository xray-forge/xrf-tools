use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_renderer::{RENDER_BUNDLE_SOURCE, RenderBundle};

/// Renderer bundle as shipped: `resources/renderer` in the application resources, or the renderer checkout in
/// development builds.
pub struct PackagedBundle {
  root: PathBuf,
}

impl PackagedBundle {
  /// Bundle path inside a packaged application's resources.
  pub(crate) const PACKAGED: &'static str = "resources/renderer";

  pub fn locate(resource_dir: Option<&Path>) -> Self {
    let root: PathBuf = resource_dir
      .map(|dir| dir.join(Self::PACKAGED))
      .filter(|dir| dir.is_dir())
      .unwrap_or_else(|| PathBuf::from(RENDER_BUNDLE_SOURCE));

    log::info!("Renderer bundle read from {}", root.display());

    Self { root }
  }
}

impl RenderBundle for PackagedBundle {
  fn read_bundled(&self, path: &str) -> XrfResult<Vec<u8>> {
    let file: PathBuf = self.root.join(path);

    std::fs::read(&file).map_err(|error| {
      XrfError::new_io_error(
        format!("Renderer bundle file '{}' cannot be read: {error}", file.display()),
        error.kind(),
      )
    })
  }

  fn locate_bundled(&self, path: &str) -> Option<PathBuf> {
    Some(self.root.join(path)).filter(|file| file.is_file())
  }
}
