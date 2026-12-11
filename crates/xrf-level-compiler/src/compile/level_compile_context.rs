use std::collections::BTreeMap;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::FileSource;
use xrf_level::BuildPrjFile;
use xrf_shaders::ShaderCompilerFile;

use crate::compile::level_compile_settings::LevelCompileSettings;

/// What a compile's step reads: the level's files, with what earlier steps wrote, the libraries read once for every
/// step, and the textures.
#[derive(Clone, Copy)]
pub(crate) struct LevelCompileContext<'a> {
  pub(crate) files: &'a BTreeMap<String, Vec<u8>>,
  /// `build.prj`, read where a step reads it.
  pub(crate) project: Option<&'a BuildPrjFile>,
  /// `shaders_xrlc.xr`, read where a step reads it.
  pub(crate) library: Option<&'a ShaderCompilerFile>,
  pub(crate) textures: &'a dyn FileSource,
  pub(crate) settings: &'a LevelCompileSettings<'a>,
}

impl<'a> LevelCompileContext<'a> {
  /// The level's file `name`, a copy for a reader taking its bytes whole.
  ///
  /// # Errors
  ///
  /// Returns a not found error when the level holds no such file, which the compile's checks refuse first.
  pub(crate) fn read(&self, name: &str) -> XrfResult<Vec<u8>> {
    self
      .files
      .get(name)
      .cloned()
      .ok_or_else(|| XrfError::not_found(format!("The level holds no {name}")))
  }

  /// `build.prj`.
  ///
  /// # Errors
  ///
  /// Returns an internal error where the compile read none, which only a step not reading it may.
  pub(crate) fn get_project(&self) -> XrfResult<&'a BuildPrjFile> {
    self
      .project
      .ok_or_else(|| XrfError::internal("A step reading build.prj ran without it"))
  }

  /// `shaders_xrlc.xr`.
  ///
  /// # Errors
  ///
  /// Returns an internal error where the compile read none, which only a step not reading it may.
  pub(crate) fn get_library(&self) -> XrfResult<&'a ShaderCompilerFile> {
    self
      .library
      .ok_or_else(|| XrfError::internal("A step reading shaders_xrlc.xr ran without it"))
  }
}
