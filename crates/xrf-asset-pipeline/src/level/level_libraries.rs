use xrf_error::{XrfError, XrfResult};
use xrf_gamemtl::GameMtlFile;
use xrf_level_rawdata::{LevelBuildRequest, LevelDecompileRequest, LevelSourceFile};
use xrf_shaders::ShaderCompilerFile;
use xrf_vfs::{XrayAsset, XraySearch};

use crate::decompile::DecompilePlan;

/// What every level of a gamedata is decompiled with, each where the rawdata is to hold it, as it is compiled with the
/// same.
#[derive(Default)]
pub(crate) struct LevelLibraries {
  pub(crate) game_materials: Option<LevelSourceFile>,
  pub(crate) compiler_shaders: Option<LevelSourceFile>,
  /// The spawn a new game starts from, whose objects a level is played with.
  pub(crate) game_spawn: Option<LevelSourceFile>,
  /// The engine's shaders, which a build takes where they are there.
  pub(crate) shaders: Option<LevelSourceFile>,
}

impl LevelLibraries {
  /// Those of `plan`, or none of them where it decompiles no level.
  ///
  /// # Errors
  ///
  /// Returns an error when one cannot be read.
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

  /// The two a level cannot be decompiled or compiled without.
  ///
  /// # Errors
  ///
  /// Returns an unsupported error naming the one missing.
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
