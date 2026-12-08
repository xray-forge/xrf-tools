use std::ffi::OsStr;
use std::iter;
use std::path::{Path, PathBuf};

use xrf_chunk::narrow_format_size;
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_ltx::LtxDialect;
use xrf_report::Report;
use xrf_spawn::SpawnSectionClasses;
use xrf_utils::WrittenFiles;

use crate::game_spawn::game_spawn_build::GameSpawnBuild;
use crate::game_spawn::game_spawn_builder::GameSpawnBuilder;
use crate::game_spawn::game_spawn_level::GameSpawnLevel;
use crate::game_spawn::game_spawn_report::GameSpawnReport;
use crate::gamedata::game_spawn_outcome::GameSpawnOutcome;
use crate::gamedata::game_spawn_request::GameSpawnRequest;
use crate::gamedata::spawn_game_level::SpawnGameLevel;
use crate::gamedata::spawn_game_levels::SpawnGameLevels;
use crate::gamedata::spawn_level_files::SpawnLevelFiles;
use crate::gamedata::spawn_listed_level::SpawnListedLevel;
use crate::output::spawn_disk_writer::SpawnDiskWriter;
use crate::output::spawn_file_writer::SpawnFileWriter;

/// The game spawn build over a gamedata root, as `xrAI -s` reads `$game_levels$` and writes `$game_spawn$`.
///
/// Objects read as the class their section has in the game's configs ([`SpawnSectionClasses`]). Level graphs are
/// built in parallel with the same result.
pub struct GameSpawnGamedata;

impl GameSpawnGamedata {
  /// The job progress key of a build's three stages: levels read, spawn built, spawn written.
  pub const PROGRESS_STAGES: &'static str = "stages";

  /// Builds the spawn `request` asks for and writes it at its path, as [`Self::build_into`] does with
  /// [`SpawnDiskWriter`].
  ///
  /// # Errors
  ///
  /// As [`Self::build_into`].
  pub fn build(request: &GameSpawnRequest, dialect: &dyn LtxDialect, job: &JobHandle) -> XrfResult<GameSpawnOutcome> {
    Self::build_into(request, dialect, job, &mut SpawnDiskWriter)
  }

  /// Builds the spawn `request` asks for and hands it to `writer` for its path, stopping between stages where `job` is
  /// cancelled. The game's configs are read under `dialect`; where they do not read, as with includes not on disk,
  /// each section's class comes from the table alone and the report says why.
  ///
  /// # Errors
  ///
  /// Returns an error when the name is no plain file name, the request asks for no level or one twice, the level list
  /// does not read or lacks a level to build, a level's files do not read, an object's section has no class,
  /// `GameSpawnBuilder::build` refuses, an unforced request finds the spawn present in any case of its name, the job is
  /// cancelled, or `writer` refuses the spawn.
  pub fn build_into(
    request: &GameSpawnRequest,
    dialect: &dyn LtxDialect,
    job: &JobHandle,
    writer: &mut dyn SpawnFileWriter,
  ) -> XrfResult<GameSpawnOutcome> {
    if request.name.is_empty() || Path::new(&request.name).file_name() != Some(OsStr::new(&request.name)) {
      return Err(XrfError::new_invalid_error(format!(
        "The spawn's name '{}' is not a file name",
        request.name
      )));
    }

    let destination: PathBuf = request.get_spawn_path();

    WrittenFiles::of_path(&destination).assert_free(request.is_forced)?;

    let stages: JobScope = job.enter(Self::PROGRESS_STAGES, Some(3));

    job.set_detail(Some(String::from("Reading the levels")));

    let levels_root: PathBuf = request.get_levels_root();
    let listed: SpawnGameLevels = SpawnGameLevels::read_from_path(&request.gamedata.join(SpawnGameLevels::PATH))?;
    let selected: Vec<&SpawnGameLevel> = Self::select(&listed, request, &levels_root)?;
    let (classes, unread): (SpawnSectionClasses, Option<XrfError>) =
      match SpawnSectionClasses::read_from_gamedata(&request.gamedata, dialect) {
        Ok(classes) => (classes, None),
        Err(error) => (SpawnSectionClasses::default(), Some(error)),
      };
    let files: Vec<SpawnLevelFiles> = selected
      .par_iter()
      .map(|level| SpawnLevelFiles::read(&levels_root.join(&level.name), &level.name, &classes))
      .collect::<XrfResult<_>>()?;
    let inputs: Vec<GameSpawnLevel<'_>> = files
      .iter()
      .zip(&selected)
      .map(|(files, level)| files.get_input(level))
      .collect();

    stages.advance();
    job.check_cancelled()?;
    job.set_detail(Some(String::from("Building the spawn")));

    let build: GameSpawnBuild = GameSpawnBuilder::build(&inputs, &request.options)?;

    stages.advance();
    job.check_cancelled()?;
    job.set_detail(Some(destination.display().to_string()));
    writer.write(&destination, &build.spawn)?;
    stages.advance();

    Ok(GameSpawnOutcome {
      path: destination.display().to_string(),
      levels: build
        .spawn
        .graphs
        .levels
        .iter()
        .map(|level| level.name.clone())
        .collect(),
      guid: build.spawn.header.guid,
      graph_guid: build.spawn.graphs.header.guid,
      objects: build.spawn.header.objects_count,
      artefact_points: narrow_format_size(build.spawn.artefact_spawn.nodes.len(), "A spawn's artefact point count")?,
      patrols: narrow_format_size(build.spawn.patrols.patrols.len(), "A spawn's patrol count")?,
      report: Report::new(
        iter::once(GameSpawnReport::get_configs(unread.as_ref()))
          .chain(build.report.checks().iter().cloned())
          .collect(),
      ),
    })
  }

  /// The levels `gamedata`'s `configs/game_levels.ltx` lists, in its order, without the entries a build passes over.
  ///
  /// Each is marked by whether its directory under `levels_root` holds what a build reads.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when the level list does not read.
  pub fn list_levels(gamedata: &Path, levels_root: &Path) -> XrfResult<Vec<SpawnListedLevel>> {
    let listed: SpawnGameLevels = SpawnGameLevels::read_from_path(&gamedata.join(SpawnGameLevels::PATH))?;

    Ok(
      listed
        .levels
        .into_iter()
        .map(|level| SpawnListedLevel {
          is_complete: SpawnLevelFiles::is_complete(&levels_root.join(&level.name)),
          name: level.name,
          caption: level.caption,
          id: level.id,
        })
        .collect(),
    )
  }

  /// The levels asked for, refusing a repeat, or every listed level whose directory under `levels_root` is complete.
  fn select<'a>(
    listed: &'a SpawnGameLevels,
    request: &GameSpawnRequest,
    levels_root: &Path,
  ) -> XrfResult<Vec<&'a SpawnGameLevel>> {
    let Some(names) = &request.levels else {
      let complete: Vec<&SpawnGameLevel> = listed
        .levels
        .iter()
        .filter(|level| SpawnLevelFiles::is_complete(&levels_root.join(&level.name)))
        .collect();

      return if complete.is_empty() {
        Err(XrfError::new_invalid_error(
          "No level the game lists holds level.ai, level.spawn and level.game",
        ))
      } else {
        Ok(complete)
      };
    };

    if names.is_empty() {
      return Err(XrfError::new_invalid_error("No level is asked for"));
    }

    let mut selected: Vec<&SpawnGameLevel> = Vec::new();

    for name in names {
      let level: &SpawnGameLevel = listed.find(name)?;

      if selected.iter().any(|it| it.name == level.name) {
        return Err(XrfError::new_invalid_error(format!("Level {name} is asked for twice")));
      }

      selected.push(level);
    }

    Ok(selected)
  }
}
