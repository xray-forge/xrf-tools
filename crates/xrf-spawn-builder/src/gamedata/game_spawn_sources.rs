use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_ltx::Ltx;
use xrf_spawn::SpawnSectionClasses;

use crate::game_spawn::game_spawn_build::GameSpawnBuild;
use crate::game_spawn::game_spawn_builder::GameSpawnBuilder;
use crate::game_spawn::game_spawn_level::GameSpawnLevel;
use crate::game_spawn::game_spawn_options::GameSpawnOptions;
use crate::gamedata::spawn_game_level::SpawnGameLevel;
use crate::gamedata::spawn_game_levels::SpawnGameLevels;
use crate::gamedata::spawn_level_files::SpawnLevelFiles;
use crate::gamedata::spawn_level_source::SpawnLevelSource;

/// What a game spawn is built from where no gamedata root holds it: levels in hand, as of an archive or of a tree still
/// being written.
#[derive(Debug)]
pub struct GameSpawnSources {
  /// The game's `configs/game_levels.ltx`.
  pub level_list: Ltx,
  /// The class each section's objects are created as.
  pub classes: SpawnSectionClasses,
  /// The levels to build, each once.
  pub levels: Vec<SpawnLevelSource>,
}

impl GameSpawnSources {
  /// Builds the spawn of the levels, with the same result as `GameSpawnGamedata::build` of a root holding them.
  ///
  /// # Errors
  ///
  /// Returns an error when the list does not read or lacks a level, a level is there twice or its files do not read, or
  /// `GameSpawnBuilder::build` refuses.
  pub fn build(self, options: &GameSpawnOptions) -> XrfResult<GameSpawnBuild> {
    let listed: SpawnGameLevels = SpawnGameLevels::from_ltx(&self.level_list)?;
    let mut selected: Vec<&SpawnGameLevel> = Vec::with_capacity(self.levels.len());

    for source in &self.levels {
      let level: &SpawnGameLevel = listed.find(&source.name)?;

      if selected.iter().any(|it| it.name == level.name) {
        return Err(XrfError::invalid(format!("Level {} is asked for twice", source.name)));
      }

      selected.push(level);
    }

    let classes: &SpawnSectionClasses = &self.classes;
    let files: Vec<SpawnLevelFiles> = self
      .levels
      .into_par_iter()
      .map(|source| SpawnLevelFiles::read_from_source(source, classes))
      .collect::<XrfResult<_>>()?;
    let inputs: Vec<GameSpawnLevel<'_>> = files
      .iter()
      .zip(selected)
      .map(|(files, level)| files.get_input(level))
      .collect();

    GameSpawnBuilder::build(&inputs, options)
  }
}
