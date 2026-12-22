use std::path::PathBuf;

use xrf_directories::InstallLayout;

/// The libraries a release ships in the `bin/` beside the CLI's executable, as every application's install holds them.
pub struct BundledLibrary;

impl BundledLibrary {
  const DXC: &'static str = "dxcompiler.dll";

  /// DXC's library, with which a GPU traces a level's rays on D3D12, where it is installed; none otherwise.
  pub fn find_dxc() -> Option<PathBuf> {
    InstallLayout::locate_executable()?.locate_library(Self::DXC)
  }
}
