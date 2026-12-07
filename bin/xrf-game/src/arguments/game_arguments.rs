use std::path::PathBuf;

use clap::Parser;
use xrf_directories::InstallLayout;
use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementMode;
use xrf_game_settings::GamePreset;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::host::game_file_system::GameFileSystem;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// Game command line: game tree, the game started at once, movement mode and per-run settings over the settings file.
#[derive(Clone, Debug, Default, Parser)]
#[command(name = "xrf-game", version, about = "The XRF game")]
pub struct GameArguments {
  /// X-Ray game tree root: an installation with packed archives, or a loose `gamedata`. Without it the tree is the
  /// folder holding the executable.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// Spawn to start a new game from at once (`all` for `spawns\all.spawn`), as the console's `start` does; the level is
  /// the one its actor stands on. Without it the game starts with no game running.
  #[arg(long, value_name = "SPAWN")]
  pub start: Option<String>,
  /// Serves control endpoint requests over standard input and output, as the MCP bridge (`xrf-game-mcp`) starts the
  /// game; input ending quits.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge's `game_attach`, writing `attach.json` to the game folder; a bridge
  /// leaving quits nothing. Ignored with `--mcp`.
  #[arg(long)]
  pub listen: bool,
  /// Movement mode of every game the run starts, flying by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// Preset used in place of the settings file's.
  #[arg(long)]
  pub preset: Option<GamePreset>,
  /// Simulation seed of the game `--start` begins, so the same seed starts the same game; without it a new one is made
  /// and logged.
  #[arg(long)]
  pub seed: Option<u64>,
  /// Recording file of the game `--start` begins, created anew: every command with its tick and a state digest each
  /// simulated second, until that game ends. Beside `--replay`, the replay is recorded again to its end with this
  /// build's digests, the way to keep a recording whose digests a change to the state moved.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Recording file to replay on the same tree, ignoring input until its end and logging digest mismatches, then
  /// playing on. Spawn, seed and mode come from the recording, so naming them is refused, as is `--record` naming the
  /// same file.
  #[arg(long, value_name = "FILE")]
  pub replay: Option<PathBuf>,
  /// Steps the `--replay`'s ticks back to back instead of each at its instant, so checking a recording takes the time
  /// its steps take rather than the time it was played for; from the replay's end the game plays at its rate.
  #[arg(long)]
  pub fast_forward: bool,
  /// Starts the game `--start` or `--replay` begins paused at the first tick until `pause off`, the Pause key or
  /// `step`; a replay is then stepped from its start.
  #[arg(long)]
  pub paused: bool,
  /// Whether window keyboard, mouse and gamepads play from the start. `off` leaves only control endpoint input, so an
  /// agent-driven run holds its pose until `window_input on`; close and resize work either way.
  #[arg(long, value_enum, value_name = "ON|OFF", default_value_t)]
  pub window_input: GameWindowInputArgument,
  /// Writes the shaders compiled into the game as `.wgsl` files to the folder named, `gamedata\shaders\xrf` under the
  /// tree without one, and quits: the sources a file of the same path under the tree's `shaders\xrf` overrides.
  #[arg(long, value_name = "FOLDER", num_args = 0..=1)]
  pub export_shaders: Option<Option<PathBuf>>,
  /// Per-run setting as a dotted path and value (`view.shadows.resolution=4096`), repeatable, applied in order and
  /// never saved.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
}

impl GameArguments {
  /// Returns the game tree every game of the run is started on: `--root`, or else the folder holding the executable.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is named and the executable's folder cannot be found.
  pub fn read_tree(&self) -> XrfResult<PathBuf> {
    if let Some(root) = &self.root {
      return Ok(root.clone());
    }

    InstallLayout::locate_executable()
      .map(|layout| layout.get_root().to_path_buf())
      .ok_or_else(|| {
        XrfError::new_invalid_error("the executable's folder is unknown: name the game tree with --root <path>")
      })
  }

  /// Returns the folder `--export-shaders` writes the game's shaders to, `None` when it is not given.
  ///
  /// # Errors
  ///
  /// Returns an error when it names no folder and no tree is found (`read_tree`).
  pub fn read_shader_export(&self) -> XrfResult<Option<PathBuf>> {
    match &self.export_shaders {
      None => Ok(None),
      Some(Some(folder)) => Ok(Some(folder.clone())),
      Some(None) => Ok(Some(self.read_tree()?.join("gamedata").join("shaders").join("xrf"))),
    }
  }

  /// Returns the movement mode every game of the run plays in.
  pub fn read_mode(&self) -> MovementMode {
    match self.mode.unwrap_or_default() {
      GameModeArgument::Fly => MovementMode::Fly,
      GameModeArgument::Walk => MovementMode::Walk,
    }
  }

  /// Returns the game the command line starts at once: `--start`'s spawn with seed, recording and pause, or for a
  /// replay the recording header's game; `None` when it starts none.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, the arguments conflict (`check_start`, `check_replay`), the spawn name is
  /// no name, or the replay header cannot be read.
  pub fn read_start(&self) -> XrfResult<Option<GameLoadRequest>> {
    let tree: PathBuf = self.read_tree()?;

    if let Some(reason) = self.check_replay().or_else(|| self.check_start()) {
      return Err(XrfError::new_invalid_error(reason));
    }

    // A replay starts what its recording did.
    if let Some(file) = &self.replay {
      let header: GameRecordingHeader = GameReplay::read_header(file)?;

      return Ok(Some(GameLoadRequest {
        tree,
        spawn: header.spawn,
        game: GameLoadSource::New { seed: header.seed },
        mode: header.mode,
        recording: Some(GameRecordingRequest::Replay {
          file: file.clone(),
          record: self.record.clone(),
          is_fast_forward: self.fast_forward,
        }),
        is_paused: self.paused,
      }));
    }

    let Some(spawn) = self.start.clone() else {
      return Ok(None);
    };

    if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
      return Err(XrfError::new_invalid_error(reason));
    }

    Ok(Some(GameLoadRequest {
      tree,
      spawn,
      game: GameLoadSource::new_game(self.seed),
      mode: self.read_mode(),
      recording: self.record.clone().map(GameRecordingRequest::Record),
      is_paused: self.paused,
    }))
  }

  /// Returns why a replay conflicts with a start, mode or seed, or with `--record` naming its file, or why
  /// `--fast-forward` is given with no replay, if so. Worded
  /// as the bridge's `GameLaunch::check`, which a test holds.
  pub(crate) fn check_replay(&self) -> Option<String> {
    let Some(replay) = self.replay.as_ref() else {
      return self
        .fast_forward
        .then(|| String::from("'fast_forward' is of a replay: name its 'replay' too"));
    };

    if self.record.as_ref() == Some(replay) {
      return Some(String::from(
        "'replay' and 'record' name the same file: a replay is recorded again into a new file",
      ));
    }

    [
      ("spawn", self.start.is_some()),
      ("mode", self.mode.is_some()),
      ("seed", self.seed.is_some()),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| {
      format!("'{name}' cannot go with 'replay': a replay takes its spawn, seed and mode from its recording")
    })
  }

  /// Returns why an option of the game started at once is given with none started, if so. Worded as the bridge's
  /// `GameLaunch::check`, which a test holds.
  pub(crate) fn check_start(&self) -> Option<String> {
    if self.start.is_some() || self.replay.is_some() {
      return None;
    }

    [
      ("seed", self.seed.is_some()),
      ("record", self.record.is_some()),
      ("paused", self.paused),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| format!("'{name}' is of the game started at once: name its 'spawn' too"))
  }
}
