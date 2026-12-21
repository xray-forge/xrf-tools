use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_renderer_contract::RenderShaderFile;

/// The WGSL modules compiled into the renderer, as the build script lists them from the crate's `shaders/` directory:
/// each by the name an `#import` gives it, its path under `shaders/` without the extension. An application overrides
/// one by handing the renderer a source under the same name (`RenderCommand::ShaderOverrides`).
pub struct EmbeddedShaders;

impl EmbeddedShaders {
  const MODULES: &'static [(&'static str, &'static str)] = include!(concat!(env!("OUT_DIR"), "/shader_modules.rs"));

  /// Every module's name and source.
  pub fn list() -> &'static [(&'static str, &'static str)] {
    Self::MODULES
  }

  /// Every module's name.
  pub fn list_names() -> impl Iterator<Item = &'static str> {
    Self::MODULES.iter().map(|(name, _)| *name)
  }

  /// The file of module `name` under `directory` (`RenderShaderFile`).
  pub fn get_file(directory: &Path, name: &str) -> PathBuf {
    directory.join(RenderShaderFile::get_path(name))
  }

  /// Writes every module under `directory` as its file (`get_file`), creating directories as needed; answers how many.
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
