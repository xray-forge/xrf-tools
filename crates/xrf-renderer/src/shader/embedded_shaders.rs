use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_renderer_contract::RenderShaderFile;

/// WGSL modules compiled into the renderer, listed by the build script from the crate's `shaders/` directory.
///
/// A module's name is its path under `shaders/` without the extension, as `#import` gives it. An application overrides
/// one by handing the renderer a source under the same name (`RenderCommand::ShaderOverrides`).
pub struct EmbeddedShaders;

impl EmbeddedShaders {
  const MODULES: &'static [(&'static str, &'static str)] = include!(concat!(env!("OUT_DIR"), "/shader_modules.rs"));

  /// Returns the name and source of every module.
  pub fn list() -> &'static [(&'static str, &'static str)] {
    Self::MODULES
  }

  /// Returns the name of every module.
  pub fn list_names() -> impl Iterator<Item = &'static str> {
    Self::MODULES.iter().map(|(name, _)| *name)
  }

  /// Returns the file of module `name` under `directory` (`RenderShaderFile`).
  pub fn get_file(directory: &Path, name: &str) -> PathBuf {
    directory.join(RenderShaderFile::get_path(name))
  }

  /// Writes every module to its file under `directory` (`get_file`), creating directories as needed, and returns the
  /// count.
  ///
  /// # Errors
  ///
  /// Returns an error when a directory cannot be created or a file cannot be written.
  pub fn export(directory: &Path) -> XrfResult<usize> {
    for (name, source) in Self::MODULES {
      let file: PathBuf = Self::get_file(directory, name);

      if let Some(parent) = file.parent() {
        xrf_fs::create_dir_all(parent)?;
      }

      xrf_fs::write(&file, source)?;
    }

    Ok(Self::MODULES.len())
  }
}
