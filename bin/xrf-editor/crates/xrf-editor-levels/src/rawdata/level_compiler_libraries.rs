use std::path::{Path, PathBuf};

use xrf_directories::InstallLayout;

/// The libraries the editor hands the level compiler: the renderer's DXC, which lets the GPU steps trace on D3D12.
pub(crate) struct LevelCompilerLibraries {
  pub(crate) dxc: Option<PathBuf>,
}

impl LevelCompilerLibraries {
  /// DXC's library file.
  const DXC: &'static str = "dxcompiler.dll";

  /// The libraries in the `bin/` of the install Tauri resolves its resources to; without DXC the steps trace on
  /// Vulkan.
  pub(crate) fn locate(resource_dir: Option<&Path>) -> Self {
    Self {
      dxc: resource_dir.and_then(|root| InstallLayout::new(root.to_path_buf()).locate_library(Self::DXC)),
    }
  }
}
