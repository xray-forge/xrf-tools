use xray_spawn::{AnySpawnFile, SpawnFile};
use xray_spawn_builder::{GameSpawnBuild, GameSpawnDifference, GameSpawnSources, GameSpawnVerifier, SpawnLevelSource};
use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::decompile::{DecompilePlan, DecompiledFile, DecompiledUnit};
use crate::rule::{AssetError, AssetFinding, AssetRule, AssetUnit};
use crate::spawn::game_spawn_configs::GameSpawnConfigs;
use crate::spawn::game_spawn_level_files::GameSpawnLevelFiles;
use crate::spawn::game_spawn_recipe::GameSpawnRecipe;

/// Unpacks a game spawn into a recipe of its levels, and builds the spawn from them to check it. A spawn that was
/// changed since it was built would lose the change, so it is unpacked into its objects instead.
pub(crate) struct GameSpawnUnpacker<'a> {
  pub(crate) gamedata: &'a XraySearch,
  pub(crate) plan: &'a DecompilePlan<'a>,
  pub(crate) job: &'a JobHandle,
}

impl GameSpawnUnpacker<'_> {
  /// Unpacks the spawn `asset`, or returns the reason no rule takes it.
  ///
  /// # Errors
  ///
  /// Returns an error when the spawn cannot be read, or the job is cancelled.
  pub(crate) fn unpack(&self, asset: &XrayAsset) -> XrfResult<Result<DecompiledUnit, AssetError>> {
    let path: &XrayLogicalPath = asset.get_logical_path();
    let bytes: Vec<u8> = self.gamedata.read_asset(asset)?;

    Ok(match self.unpack_recipe(path, &bytes) {
      Ok(Some(recipe)) => Ok(recipe),
      Ok(None) => DecompiledUnit::of(AssetUnit::new(path, AssetRule::Spawn), bytes),
      Err(error) => {
        // A cancelled build says nothing about the spawn.
        self.job.check_cancelled()?;

        DecompiledUnit::of(AssetUnit::new(path, AssetRule::Spawn), bytes).map(|mut unit| {
          unit
            .unconverted
            .get_or_insert_with(|| AssetFinding::new(path, format!("its levels would not build it: {error}")));
          unit
        })
      }
    })
  }

  /// Unpacks the spawn in `bytes` into its recipe; `None` when it is a level's own spawn.
  ///
  /// # Errors
  ///
  /// Returns an error when one of its levels is missing or does not read, or the levels build another spawn.
  fn unpack_recipe(&self, asset: &XrayLogicalPath, bytes: &[u8]) -> XrfResult<Option<DecompiledUnit>> {
    let AnySpawnFile::Game(shipped): AnySpawnFile = AnySpawnFile::read_from_bytes(bytes.to_vec())? else {
      return Ok(None);
    };
    let recipe: GameSpawnRecipe = GameSpawnRecipe {
      levels: shipped
        .graphs
        .levels
        .iter()
        .map(|level| level.name.to_lowercase())
        .collect(),
      start: None,
    };

    self.ensure_built(&recipe, &shipped)?;

    Ok(Some(DecompiledUnit {
      unit: AssetUnit::new(asset, AssetRule::GameSpawn),
      files: vec![DecompiledFile {
        path: GameSpawnRecipe::get_path(asset)?,
        bytes: recipe.to_bytes()?,
      }],
      unconverted: None,
    }))
  }

  /// Refuses a `recipe` whose levels in the gamedata build another spawn than `shipped`.
  fn ensure_built(&self, recipe: &GameSpawnRecipe, shipped: &SpawnFile) -> XrfResult {
    let configs: GameSpawnConfigs = GameSpawnConfigs::read(self.gamedata)?;
    let levels: Vec<SpawnLevelSource> = recipe
      .levels
      .iter()
      .map(|name| self.read_level(name))
      .collect::<XrfResult<_>>()?;

    self.job.check_cancelled()?;

    let build: GameSpawnBuild = GameSpawnSources {
      level_list: configs.get_level_list().clone(),
      classes: configs.classes,
      levels,
    }
    .build(&recipe.get_options())?;
    let differences: Vec<String> = GameSpawnVerifier::verify(&build.spawn, shipped)
      .iter()
      .map(GameSpawnDifference::to_string)
      .collect();

    if differences.is_empty() {
      Ok(())
    } else {
      Err(XrfError::unsupported(differences.join("; ")))
    }
  }

  fn read_level(&self, name: &str) -> XrfResult<SpawnLevelSource> {
    let files: GameSpawnLevelFiles = GameSpawnLevelFiles::of(name)?;
    let read = |path: &XrayLogicalPath| -> XrfResult<Option<Vec<u8>>> {
      self
        .plan
        .find(path.as_str())?
        .map(|asset| self.gamedata.read_asset(asset))
        .transpose()
    };
    let read_required = |path: &XrayLogicalPath| -> XrfResult<Vec<u8>> {
      read(path)?.ok_or_else(|| XrfError::not_found(format!("the gamedata holds no {path}")))
    };

    Ok(SpawnLevelSource {
      name: name.to_owned(),
      ai_map: read_required(&files.ai_map)?,
      spawn: read_required(&files.spawn)?,
      game: read(&files.game)?,
    })
  }
}
