use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};

use crate::host::render_resources::{RENDER_RESOURCES_SOURCE, RenderResources};

/// The renderer resources as a test reads them: the renderer's checkout, or a folder holding none of it.
pub(crate) struct TestRenderResources {
  root: PathBuf,
}

impl TestRenderResources {
  pub(crate) fn checkout() -> Self {
    Self {
      root: PathBuf::from(RENDER_RESOURCES_SOURCE),
    }
  }

  pub(crate) fn empty() -> Self {
    Self {
      root: PathBuf::from(RENDER_RESOURCES_SOURCE).join("missing"),
    }
  }
}

/// The DXC library `cargo make fetch-sdks` placed in the checkout, which a test's D3D12 compiles shaders with as the
/// application's does.
pub(crate) fn checkout_dxc() -> Option<PathBuf> {
  Some(PathBuf::from(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../.sdks/dxc/dxcompiler.dll"
  )))
  .filter(|file| file.is_file())
}

impl RenderResources for TestRenderResources {
  fn read_bundled(&self, path: &str) -> XrfResult<Vec<u8>> {
    std::fs::read(self.root.join(path))
      .map_err(|error| XrfError::new_io_error(format!("Bundled '{path}' cannot be read: {error}"), error.kind()))
  }

  fn locate_bundled(&self, path: &str) -> Option<PathBuf> {
    Some(self.root.join(path)).filter(|file| file.is_file())
  }
}
