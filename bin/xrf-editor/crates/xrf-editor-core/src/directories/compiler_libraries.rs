use std::path::{Path, PathBuf};

use xrf_directories::InstallLayout;

/// Libraries the editor passes to its compilers: DXC, with which a level's GPU steps trace on D3D12.
pub struct CompilerLibraries {
  pub dxc: Option<PathBuf>,
}

impl CompilerLibraries {
  /// File name of the DXC library.
  const DXC: &'static str = "dxcompiler.dll";

  /// Finds the libraries in the `bin/` directory of the install. Without DXC, the GPU steps trace on Vulkan.
  pub fn locate(resource_directory: Option<&Path>) -> Self {
    Self {
      dxc: resource_directory.and_then(|root| InstallLayout::new(root.to_path_buf()).locate_library(Self::DXC)),
    }
  }
}
