use std::path::PathBuf;
use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionIssue, DefinitionIssues, DefinitionLayer};
use xrf_error::{XrfError, XrfResult};
use xrf_game_config::ConfigFile;
use xrf_game_definition::DefinitionLoader;
use xrf_game_state::{GameDefinitions, LevelContents, ScenarioDefinitions};
use xrf_job::parallel::prelude::*;
use xrf_model_definition::ModelDefinitions;
use xrf_report::Severity;
use xrf_sound_definition::SoundDefinitions;

use crate::host::game_file_system::GameFileSystem;
use crate::scenario::game_scenario_files::GameScenarioFiles;

/// Definition files of a tree, or of scenarios beside it, as read into `T`, with their issues.
#[derive(Debug)]
pub(crate) struct GameDefinitionFiles<T> {
  /// Definitions as read. A game may take them only through [`Self::into_definitions`].
  pub(crate) definitions: T,
  pub(crate) issues: DefinitionIssues,
  /// Duration of the read.
  pub(crate) elapsed: Duration,
}

impl GameDefinitionFiles<GameDefinitions> {
  /// Reads the definitions of `files` for the sections of `system`, the tree's `system.ltx`; `None` when it does not
  /// resolve. They may name the `sounds` of the tree.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read(
    files: &GameFileSystem,
    system: Option<&ConfigFile>,
    sounds: &SoundDefinitions,
  ) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut loader: DefinitionLoader =
      DefinitionLoader::new(GameDefinitions::list_kinds(), &[files.read_definitions()?])
        .with_others(sounds.get_names().clone());
    let definitions: GameDefinitions = GameDefinitions::read(&mut loader, system);

    Ok(Self {
      definitions,
      issues: loader.finish(),
      elapsed: started.elapsed(),
    })
  }
}

impl GameDefinitionFiles<SoundDefinitions> {
  /// Reads the definitions of the sounds in `files`, which declare nothing when one of the issues is a failure.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read_sounds(files: &GameFileSystem) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let definitions: SoundDefinitions = SoundDefinitions::read(&[files.read_sound_definitions()?], &mut issues);

    Ok(Self {
      definitions,
      issues,
      elapsed: started.elapsed(),
    })
  }
}

impl GameDefinitionFiles<ModelDefinitions> {
  /// Reads the definitions of the models in `files`.
  ///
  /// # Errors
  ///
  /// Returns an error when the tree cannot be searched.
  pub(crate) fn read_models(files: &GameFileSystem) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let layer: DefinitionLayer = files.read_model_definitions(&mut issues)?;
    let definitions: ModelDefinitions = ModelDefinitions::read(&[layer], &mut issues);

    Ok(Self {
      definitions,
      issues,
      elapsed: started.elapsed(),
    })
  }
}

impl GameDefinitionFiles<LevelContents> {
  /// Reads the contents of `level` from its own definition files in `files`, for the game of `game`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read_level(files: &GameFileSystem, level: &str, game: &GameDefinitions) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut loader: DefinitionLoader =
      DefinitionLoader::new(GameDefinitions::list_kinds(), &[files.read_level_definitions(level)?])
        .with_others(game.get_names().clone());
    let definitions: LevelContents = LevelContents::read(&mut loader, level, game);

    Ok(Self {
      definitions,
      issues: loader.finish(),
      elapsed: started.elapsed(),
    })
  }
}

impl GameDefinitionFiles<ScenarioDefinitions> {
  /// Reads the scenarios of the files at `paths`, outside the tree, for the game of `game`. Take them through
  /// [`Self::into_checked_definitions`].
  ///
  /// # Errors
  ///
  /// Returns an error as [`GameScenarioFiles::read`] does.
  pub(crate) fn read_scenarios(paths: &[PathBuf], game: &GameDefinitions) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let mut loader: DefinitionLoader =
      DefinitionLoader::new(GameDefinitions::list_kinds(), &[GameScenarioFiles::read(paths)?])
        .with_others(game.get_names().clone());
    let definitions: ScenarioDefinitions = ScenarioDefinitions::read(&mut loader, game);

    Ok(Self {
      definitions,
      issues: loader.finish(),
      elapsed: started.elapsed(),
    })
  }
}

impl GameDefinitionFiles<BTreeMap<String, LevelContents>> {
  /// Reads the contents of every level of `game`, by name, in parallel on the installed pool.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read_levels(files: &GameFileSystem, game: &GameDefinitions) -> XrfResult<Self> {
    let started: Instant = Instant::now();
    let names: Vec<&str> = game.levels.list_names().collect();
    let read: Vec<GameDefinitionFiles<LevelContents>> = names
      .par_iter()
      .with_max_len(1)
      .map(|name| GameDefinitionFiles::read_level(files, name, game))
      .collect::<XrfResult<_>>()?;
    let mut definitions: BTreeMap<String, LevelContents> = BTreeMap::new();
    let mut issues: DefinitionIssues = DefinitionIssues::default();

    for (name, level) in names.into_iter().zip(read) {
      definitions.insert(String::from(name), level.definitions);
      issues.append(level.issues);
    }

    Ok(Self {
      definitions,
      issues,
      elapsed: started.elapsed(),
    })
  }
}

impl<T> GameDefinitionFiles<T> {
  /// Returns the definitions for a game, and logs the warnings.
  ///
  /// # Errors
  ///
  /// Returns an error naming every failure with its file and line.
  pub(crate) fn into_definitions(self) -> XrfResult<T> {
    let (failures, warnings): (Vec<&DefinitionIssue>, Vec<&DefinitionIssue>) = self
      .issues
      .iter()
      .partition(|issue| issue.severity == Severity::Failure);

    for warning in warnings {
      log::warn!("Definitions: {warning}");
    }

    if failures.is_empty() {
      return Ok(self.definitions);
    }

    Err(Self::create_error(failures))
  }

  /// Returns the definitions of a test, where a warning is an error too: what is misspelt there would not be checked.
  ///
  /// # Errors
  ///
  /// Returns an error naming every issue with its file and line.
  pub(crate) fn into_checked_definitions(self) -> XrfResult<T> {
    if self.issues.is_empty() {
      Ok(self.definitions)
    } else {
      Err(Self::create_error(self.issues.iter()))
    }
  }

  fn create_error<'i>(issues: impl IntoIterator<Item = &'i DefinitionIssue>) -> XrfError {
    let lines: Vec<String> = issues.into_iter().map(ToString::to_string).collect();

    XrfError::invalid(format!("the definition files do not load:\n{}", lines.join("\n")))
  }
}
