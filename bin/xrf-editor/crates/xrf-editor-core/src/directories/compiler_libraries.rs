use std::path::{Path, PathBuf};

use xrf_directories::InstallLayout;

/// The libraries the editor hands its compilers: the renderer's DXC, which lets a level's GPU steps trace on D3D12.
pub struct CompilerLibraries {
  pub dxc: Option<PathBuf>,
}

impl CompilerLibraries {
  /// DXC's library file.
  const DXC: &'static str = "dxcompiler.dll";

  /// The libraries in the `bin/` of the install Tauri resolves its resources to; without DXC the steps trace on
  /// Vulkan.
  pub fn locate(resource_directory: Option<&Path>) -> Self {
    Self {
      dxc: resource_directory.and_then(|root| InstallLayout::new(root.to_path_buf()).locate_library(Self::DXC)),
    }
  }
}
