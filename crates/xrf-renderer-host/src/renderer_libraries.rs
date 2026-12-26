use std::path::PathBuf;

use xrf_directories::InstallLayout;
use xrf_renderer_contract::LibraryLocator;

/// Locator of the native libraries the renderer loads (DXC and the DLSS runtimes), flat in the install's `bin/`.
///
/// A development build stages them into `target/<profile>/bin/`.
pub struct RendererLibraries {
  layout: Option<InstallLayout>,
}

impl RendererLibraries {
  /// Creates the locator for the install `layout`; without a layout it finds nothing.
  pub fn new(layout: Option<InstallLayout>) -> Self {
    Self { layout }
  }
}

impl LibraryLocator for RendererLibraries {
  fn locate_library(&self, file: &str) -> Option<PathBuf> {
    self.layout.as_ref().and_then(|layout| layout.locate_library(file))
  }
}
