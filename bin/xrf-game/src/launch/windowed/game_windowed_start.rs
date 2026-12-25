use std::path::{Path, PathBuf};
use std::sync::Arc;

use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementMode;
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_server::{GameFileSystem, GameLoadRequest, GameLoadSource, GameRecordingRequest};
use xrf_game_state::GameRules;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::launch::game_replay_plan::GameReplayPlan;

/// What a window opens on: the menu, or a game started at once from a spawn, a save or a recording. Only a new game
/// names its seed and rules, so a contradiction has no value to stand in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameWindowedStart {
  /// The menu, with no game running; every game later started moves in `mode`.
  Menu {
    /// Movement mode of every game the run starts.
    mode: MovementMode,
  },
  /// A new game from a spawn (`start`), as the console's `start` starts one.
  Start {
    /// Spawn name under the tree's `spawns`, checked to name one.
    spawn: String,
    /// Simulation seed; from the clock unless given.
    seed: Option<u64>,
    /// The rules the new game is played by: the difficulty named, the stalker's unless named.
    rules: GameRules,
    /// Recording file the game is recorded to, made anew.
    record: Option<PathBuf>,
    /// Whether the game is held at its first tick.
    is_paused: bool,
    /// Movement mode of every game the run starts.
    mode: MovementMode,
  },
  /// A game from a save file (`load`), its spawn and seed the save's.
  Load {
    /// Save file opened.
    file: PathBuf,
    /// Recording file the game is recorded to from the save, made anew.
    record: Option<PathBuf>,
    /// Whether the game is held at its first tick.
    is_paused: bool,
    /// Movement mode of every game the run starts.
    mode: MovementMode,
  },
  /// A recording (`replay`), after which the game plays on unless the run ends at its end.
  Replay {
    /// The recording and what the replay does beside stepping it.
    replay: GameReplayPlan,
    /// Whether the run ends at the replay's end, its exit code the verdict (`--exit-at-end`).
    is_exit_at_end: bool,
    /// Whether the replay is held at its first tick, then stepped from its start.
    is_paused: bool,
  },
}

impl GameWindowedStart {
  /// Returns the movement mode of every game the run starts, a replay's own aside: the one named, else walking.
  pub fn get_mode(&self) -> MovementMode {
    match self {
      Self::Menu { mode } | Self::Start { mode, .. } | Self::Load { mode, .. } => *mode,
      Self::Replay { .. } => MovementMode::from(GameModeArgument::default()),
    }
  }

  /// Returns whether the run ends by itself, at its replay's end.
  pub fn is_exit_at_end(&self) -> bool {
    matches!(
      self,
      Self::Replay {
        is_exit_at_end: true,
        ..
      }
    )
  }

  /// Returns the game started at once on `tree`: a spawn's new game with its seed, rules, recording and pause, a save's
  /// on its spawn with recording and pause, or for a replay the game its recording's header names; `None` for the menu.
  ///
  /// # Errors
  ///
  /// Returns an error when the replay's header or the save does not read or names no spawn.
  pub fn read_request(&self, tree: PathBuf) -> XrfResult<Option<GameLoadRequest>> {
    Ok(match self {
      Self::Menu { .. } => None,
      Self::Start {
        spawn,
        seed,
        rules,
        record,
        is_paused,
        mode,
      } => Some(GameLoadRequest {
        tree,
        spawn: spawn.clone(),
        game: GameLoadSource::new_game(*seed, *rules),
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
