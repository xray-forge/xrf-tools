use std::path::{Path, PathBuf};

/// Engine renderer, which decides a shader's directory, include syntax and include search order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShaderRenderer {
  /// DirectX 11 renderer, with sources in `shaders/r3`.
  DirectX11,
  /// OpenGL renderer, with sources in `shaders/gl`.
  OpenGl,
}

impl ShaderRenderer {
  /// Returns the renderer's directory under the `shaders` root.
  pub const fn directory_name(self) -> &'static str {
    match self {
      Self::DirectX11 => "r3",
      Self::OpenGl => "gl",
    }
  }

  /// Returns the name shown to users.
  pub const fn display_name(self) -> &'static str {
    match self {
      Self::DirectX11 => "DirectX 11",
      Self::OpenGl => "OpenGL",
    }
  }

  /// Returns the paths the engine tries for an include, in order, without checking that they exist.
  ///
  /// DirectX 11 tries its own directory and then the shaders root; OpenGL tries only its own.
  pub fn include_candidate_paths(self, shaders_root: &Path, import_path: &str) -> Vec<PathBuf> {
    let import_path: PathBuf = Self::path_from_xray_path(import_path);
    let mut paths: Vec<PathBuf> = vec![shaders_root.join(self.directory_name()).join(&import_path)];

    if matches!(self, Self::DirectX11) {
      paths.push(shaders_root.join(import_path));
    }

    paths
  }

  fn path_from_xray_path(path: &str) -> PathBuf {
    path
      .split(['\\', '/'])
      .filter(|component| !component.is_empty())
      .collect()
  }

  // todo: Add explicit legacy renderer variants (r1, r2).
}
