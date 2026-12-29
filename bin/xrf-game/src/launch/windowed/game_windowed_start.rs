use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_movement::MovementMode;
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_server::{GameFileSystem, GameLoadRequest, GameLoadSource, GameRecordingRequest};
use xrf_game_state::GameRules;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::launch::game_replay_plan::GameReplayPlan;

/// Menu or game that a window opens on. Only a new game has a seed and rules; a save or a recording brings its own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameWindowedStart {
  /// Menu, with no game running.
  Menu {
    /// Movement mode of every game the run starts.
    mode: MovementMode,
  },
  /// New game from a spawn (`start`), as the console's `start` begins one.
  Start {
    /// Spawn name under the tree's `spawns`, without a path or an extension.
    spawn: String,
    /// Simulation seed; `None` takes one from the clock.
    seed: Option<u64>,
    /// Rules of the new game, with the named difficulty, else stalker.
    rules: GameRules,
    /// Items the player starts with; `None` for its creature's own loadout.
    loadout: Option<LoadoutChoice>,
    /// File the game is recorded to, created anew.
    record: Option<PathBuf>,
    /// Whether the game is held at its first tick.
    is_paused: bool,
    /// Movement mode of every game the run starts.
    mode: MovementMode,
  },
  /// Game from a save file (`load`), with the save's spawn and seed.
  Load {
    /// Save file opened.
    file: PathBuf,
    /// File the game is recorded to from the save, created anew.
    record: Option<PathBuf>,
    /// Whether the game is held at its first tick.
    is_paused: bool,
    /// Movement mode of every game the run starts.
    mode: MovementMode,
  },
  /// Recording (`replay`). The game plays on after it unless the run ends there.
  Replay {
    /// Recording and the work done beside stepping it.
    replay: GameReplayPlan,
    /// Whether the run ends with the replay, with the verdict as its exit code (`--exit-at-end`).
    is_exit_at_end: bool,
    /// Whether the replay is held at its first tick.
    is_paused: bool,
  },
}

impl GameWindowedStart {
  /// Returns the movement mode of the games the run starts: the named one, else walking. A replay itself uses its
  /// recording's mode.
  pub fn get_mode(&self) -> MovementMode {
    match self {
      Self::Menu { mode } | Self::Start { mode, .. } | Self::Load { mode, .. } => *mode,
      Self::Replay { .. } => MovementMode::from(GameModeArgument::default()),
    }
  }

  /// Returns whether the run ends with its replay.
  pub fn is_exit_at_end(&self) -> bool {
    matches!(
      self,
      Self::Replay {
        is_exit_at_end: true,
        ..
      }
    )
  }

  /// Returns the load request of the game started at once on `tree`; `None` for the menu.
  ///
  /// # Errors
  ///
  /// Returns an error when the replay's header or the save does not read, or when the save holds no valid spawn name.
  pub fn read_request(&self, tree: PathBuf) -> XrfResult<Option<GameLoadRequest>> {
    Ok(match self {
      Self::Menu { .. } => None,
      Self::Start {
        spawn,
        seed,
        rules,
        loadout,
        record,
        is_paused,
        mode,
      } => Some(GameLoadRequest {
        tree,
        spawn: spawn.clone(),
        game: GameLoadSource::New {
          seed: seed.unwrap_or_else(GameLoadSource::create_seed),
          rules: *rules,
          loadout: loadout.clone(),
        },
        mode: *mode,
        recording: record.clone().map(GameRecordingRequest::Record),
        is_paused: *is_paused,
      }),
      Self::Load {
        file,
        record,
        is_paused,
        mode,
      } => {
        let read: SaveRead = Self::read_save(file)?;

        Some(GameLoadRequest {
          tree,
          spawn: read.file.header.origin.spawn.clone(),
          game: GameLoadSource::Saved {
            name: read.file.header.name.clone(),
            read: Arc::new(read),
          },
          mode: *mode,
          recording: record.clone().map(GameRecordingRequest::Record),
          is_paused: *is_paused,
        })
      }
      Self::Replay {
        replay,
        is_exit_at_end,
        is_paused,
      } => Some(replay.read_start(tree, *is_exit_at_end, *is_paused)?),
    })
  }

  /// Reads the save `file` that `load` opens.
  ///
  /// # Errors
  ///
  /// Returns an error that names the file when it cannot be read, is not a save, or holds no valid spawn name.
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
