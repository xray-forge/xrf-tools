use xray_level::BuildPrjFile;
use xray_shaders::ShaderCompilerFile;
use xrf_collections::BTreeMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::FileSource;

use crate::compile::level_compile_settings::LevelCompileSettings;

/// Input of a compile step, including the files earlier steps wrote.
#[derive(Clone, Copy)]
pub(crate) struct LevelCompileContext<'a> {
  pub(crate) files: &'a BTreeMap<String, Vec<u8>>,
  /// `build.prj`, present when a step reads it.
  pub(crate) project: Option<&'a BuildPrjFile>,
  /// `shaders_xrlc.xr`, present when a step reads it.
  pub(crate) library: Option<&'a ShaderCompilerFile>,
  pub(crate) textures: &'a dyn FileSource,
  pub(crate) settings: &'a LevelCompileSettings<'a>,
}

impl<'a> LevelCompileContext<'a> {
  /// Returns a copy of the level's file `name`.
  ///
  /// # Errors
  ///
  /// Returns a not found error when the level has no such file.
  pub(crate) fn read(&self, name: &str) -> XrfResult<Vec<u8>> {
    self
      .files
      .get(name)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("The level holds no {name}")))
  }

  /// Returns `build.prj`.
  ///
  /// # Errors
  ///
  /// Returns an internal error when the compile did not read it.
  pub(crate) fn get_project(&self) -> XrfResult<&'a BuildPrjFile> {
    self
      .project
      .ok_or_else(|| XrfError::internal("A step reading build.prj ran without it"))
  }

  /// Returns `shaders_xrlc.xr`.
  ///
  /// # Errors
  ///
  /// Returns an internal error when the compile did not read it.
  pub(crate) fn get_library(&self) -> XrfResult<&'a ShaderCompilerFile> {
    self
      .library
      .ok_or_else(|| XrfError::internal("A step reading shaders_xrlc.xr ran without it"))
  }
}
