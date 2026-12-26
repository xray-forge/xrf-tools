use std::path::PathBuf;

use xrf_directories::InstallLayout;

/// Libraries a release ships in the `bin/` directory beside the CLI's executable.
pub struct BundledLibrary;

impl BundledLibrary {
  const DXC: &'static str = "dxcompiler.dll";

  /// Returns the path of DXC's library, which GPU ray tracing on D3D12 needs, or `None` when it is not installed.
  pub fn find_dxc() -> Option<PathBuf> {
    InstallLayout::locate_executable()?.locate_library(Self::DXC)
  }
}
