use xray_gamemtl::GameMtlFile;
use xray_level_rawdata::{LevelBuildRequest, LevelDecompileRequest, LevelSourceFile};
use xray_shaders::ShaderCompilerFile;
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::{XrayAsset, XraySearch};

use crate::decompile::DecompilePlan;

/// Files that every level of a gamedata is decompiled with, at the rawdata paths where the compile reads them again.
#[derive(Default)]
pub(crate) struct LevelLibraries {
  pub(crate) game_materials: Option<LevelSourceFile>,
  pub(crate) compiler_shaders: Option<LevelSourceFile>,
  /// Spawn that a new game starts from, whose objects the levels are played with.
  pub(crate) game_spawn: Option<LevelSourceFile>,
  /// Engine shader library, optional for a build.
  pub(crate) shaders: Option<LevelSourceFile>,
}

impl LevelLibraries {
  /// Reads the libraries of `plan`, or none when it has no level.
  ///
  /// # Errors
  ///
  /// Returns an error when a library cannot be read.
  pub(crate) fn read(gamedata: &XraySearch, plan: &DecompilePlan<'_>) -> XrfResult<Self> {
    if plan.levels.is_empty() {
      return Ok(Self::default());
    }

    let read = |path: &str| -> XrfResult<Option<LevelSourceFile>> {
      let Some(asset): Option<&XrayAsset> = plan.find(path)? else {
        return Ok(None);
      };

      Ok(Some(LevelSourceFile::new(
        asset.get_logical_path().file_name(),
        gamedata.read_asset(asset)?,
      )))
    };

    Ok(Self {
      game_materials: read(GameMtlFile::FILE_NAME)?,
      compiler_shaders: read(ShaderCompilerFile::FILE_NAME)?,
      game_spawn: read(&format!("spawns\\{}.spawn", LevelDecompileRequest::DEFAULT_GAME_SPAWN))?,
      shaders: read(LevelBuildRequest::SHADERS_FILE_NAME)?,
    })
  }

  /// Returns the two libraries that every level needs.
  ///
  /// # Errors
  ///
  /// Returns an unsupported error naming a missing one.
  pub(crate) fn get_required(&self) -> XrfResult<(&LevelSourceFile, &LevelSourceFile)> {
    let missing = |name: &str| XrfError::unsupported(format!("the gamedata holds no {name}, which its scene needs"));

    Ok((
      self
        .game_materials
        .as_ref()
        .ok_or_else(|| missing(GameMtlFile::FILE_NAME))?,
      self
        .compiler_shaders
        .as_ref()
        .ok_or_else(|| missing(ShaderCompilerFile::FILE_NAME))?,
    ))
  }
}
