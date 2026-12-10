use std::path::PathBuf;

use xrf_directories::InstallLayout;
use xrf_renderer_contract::LibraryLocator;

/// The native libraries the renderer loads (DXC and the DLSS runtimes), as an application ships them: flat in its
/// install's `bin/`. A development build stages them into `target/<profile>/bin/`.
pub struct RendererLibraries {
  layout: Option<InstallLayout>,
}

impl RendererLibraries {
  /// Creates the libraries of the install `layout`; without one, none is found.
  pub fn new(layout: Option<InstallLayout>) -> Self {
    Self { layout }
  }
}

impl LibraryLocator for RendererLibraries {
  fn locate_library(&self, file: &str) -> Option<PathBuf> {
    self.layout.as_ref().and_then(|layout| layout.locate_library(file))
  }
}
