use std::path::PathBuf;

use crate::host::library_locator::LibraryLocator;

/// An application shipping no native library, for a queue that never starts a GPU.
pub(crate) struct NoLibraries;

impl LibraryLocator for NoLibraries {
  fn locate_library(&self, _: &str) -> Option<PathBuf> {
    None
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
