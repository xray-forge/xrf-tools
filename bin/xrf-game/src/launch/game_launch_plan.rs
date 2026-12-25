use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::error::ErrorKind;
use clap::{CommandFactory, Parser};
use xrf_directories::InstallLayout;
use xrf_error::{XrfError, XrfResult};
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_server::{GameFileSystem, GameLoadRequest, GameLoadSource, GameRecordingRequest};

use crate::arguments::game_arguments::GameArguments;
use crate::launch::game_launch_run::GameLaunchRun;

/// What the game's command line asks a run to be: the game tree and the run, read once by [`Self::parse`] and judged
/// in one place (`GameLaunchPlan::read`), so options that cannot go together are refused before anything of a run
/// starts. What it names on disk (a save, a recording's header) is read once the run starts (`read_start`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameLaunchPlan {
  /// X-Ray game tree root (`--root`); `None` for the directory holding the executable.
  pub root: Option<PathBuf>,
  /// Whether the run reads and keeps derived data in the game's caches, off with `--no-cache`; a windowed run's
  /// `cache.is_enabled` setting can turn it off too.
  pub is_caching: bool,
  /// What the run is.
  pub run: GameLaunchRun,
}

impl GameLaunchPlan {
  /// Reads the process's command line into its plan.
  ///
  /// # Errors
  ///
  /// Returns clap's error for `--help` and `--version`, which print on standard output, and for a command line refused
  /// as [`Self::parse_from`] refuses one, which prints on standard error.
  pub fn parse() -> Result<Self, clap::Error> {
    Self::parse_from(std::env::args_os())
  }

  /// Reads command line `words`, the program's name first, into its plan.
  ///
  /// # Errors
  ///
  /// Returns clap's error for a verb or an option the game does not take, an option its verb does not take or a value
  /// it does not read, and for values that cannot go together (`GameLaunchPlan::read`), its reason written as clap
  /// writes its own, with the usage.
  pub fn parse_from<I, T>(words: I) -> Result<Self, clap::Error>
  where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
  {
    Self::read(GameArguments::try_parse_from(words)?)
      .map_err(|refusal| GameArguments::command().error(ErrorKind::ArgumentConflict, refusal))
  }

  /// Returns the game tree every game of the run is started on: `--root`, or else the directory holding the executable.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is named and the executable's directory cannot be found.
  pub fn read_tree(&self) -> XrfResult<PathBuf> {
    if let Some(root) = &self.root {
      return Ok(root.clone());
    }

    InstallLayout::locate_executable()
      .map(|layout| layout.get_root().to_path_buf())
      .ok_or_else(|| XrfError::invalid("the executable's directory is unknown: name the game tree with --root <path>"))
  }

  /// Returns the directory a shader export writes to: `directory` as named, else `gamedata\shaders\xrf` under the tree.
  ///
  /// # Errors
  ///
  /// Returns an error when it names no directory and no tree is found (`read_tree`).
  pub fn read_shader_directory(&self, directory: Option<&Path>) -> XrfResult<PathBuf> {
    match directory {
      Some(directory) => Ok(directory.to_path_buf()),
      None => Ok(self.read_tree()?.join("gamedata").join("shaders").join("xrf")),
    }
  }

  /// Returns the game the run starts at once: a spawn's new game with its seed, rules, recording and pause, a save's
  /// on its spawn with recording and pause, or for a replay the game its recording's header names; `None` when it
  /// starts none.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, or the replay's header or the save does not read or names no spawn.
  pub fn read_start(&self) -> XrfResult<Option<GameLoadRequest>> {
    match &self.run {
      GameLaunchRun::Menu { .. }
      | GameLaunchRun::Console { .. }
      | GameLaunchRun::ValidateConfigs { .. }
      | GameLaunchRun::ExportShaders { .. }
      | GameLaunchRun::ExportDefinitionDocs { .. }
      | GameLaunchRun::Help { .. } => Ok(None),
      GameLaunchRun::Start {
        spawn,
        seed,
        rules,
        record,
        is_paused,
        mode,
        ..
      } => Ok(Some(GameLoadRequest {
        tree: self.read_tree()?,
        spawn: spawn.clone(),
        game: GameLoadSource::new_game(*seed, *rules),
        mode: *mode,
        recording: record.clone().map(GameRecordingRequest::Record),
        is_paused: *is_paused,
      })),
      GameLaunchRun::Load {
        file,
        record,
        is_paused,
        mode,
        ..
      } => {
        let tree: PathBuf = self.read_tree()?;
        let read: SaveRead = Self::read_save(file)?;

        Ok(Some(GameLoadRequest {
          tree,
          spawn: read.file.header.origin.spawn.clone(),
          game: GameLoadSource::Saved {
            name: read.file.header.name.clone(),
            read: Arc::new(read),
          },
          mode: *mode,
          recording: record.clone().map(GameRecordingRequest::Record),
          is_paused: *is_paused,
        }))
      }
      GameLaunchRun::Replay {
        replay,
        is_exit_at_end,
        is_paused,
        ..
      } => replay
        .read_start(self.read_tree()?, *is_exit_at_end, *is_paused)
        .map(Some),
      GameLaunchRun::Verify(replay) => replay.read_start(self.read_tree()?, true, false).map(Some),
    }
  }

  /// Reads the save file `file` that `load` opens, which must name a spawn of the spawns directory.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it cannot be read, is not a save or names no spawn.
  fn read_save(file: &Path) -> XrfResult<SaveRead> {
    let bytes: Vec<u8> = xrf_fs::read(file).map_err(|error| {
      XrfError::io(
        format!("the save '{}' cannot be read: {error}", file.display()),
        error.kind(),
      )
    })?;
    let save: SaveFile = SaveFile::decode(&bytes)
      .map_err(|error| XrfError::invalid(format!("the save '{}' does not read: {error}", file.display())))?;

    if let Some(reason) = GameFileSystem::check_spawn_name(&save.header.origin.spawn) {
      return Err(XrfError::invalid(format!(
        "the save '{}' names no spawn: {reason}",
        file.display()
      )));
    }

    Ok(SaveRead {
      file: save,
      backup_reason: None,
    })
  }
}
