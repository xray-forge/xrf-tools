use std::borrow::Cow;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::Parser;
use xrf_directories::InstallLayout;
use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementMode;
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_settings::GamePreset;
use xrf_game_state::{
  GameFileSystem, GameLoadRequest, GameLoadSource, GameRecordingHeader, GameRecordingRequest, GameReplay, GameRules,
};
use xrf_game_wire::GameLaunchOptions;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;

/// Game command line: game tree, the game started at once, movement mode, per-run settings over the settings file, and
/// the verb answered in place of a game.
#[derive(Clone, Debug, Default, Parser)]
#[command(name = "xrf-game", version, about = "The XRF game", disable_help_subcommand = true)]
pub struct GameArguments {
  /// X-Ray game tree root: an installation with packed archives, or a loose `gamedata`. Without it the tree is the
  /// directory holding the executable.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// Spawn to start a new game from at once (`all` for `spawns\all.spawn`), as the console's `start` does; the level is
  /// the one its actor stands on. Without it the game starts with no game running.
  #[arg(long, value_name = "SPAWN")]
  pub start: Option<String>,
  /// Save file to open a game from at once, as the saves window opens one with no game running: its spawn and seed are
  /// the save's, so naming them is refused. With `--record`, the recording starts from it.
  #[arg(long, value_name = "FILE")]
  pub load: Option<PathBuf>,
  /// Replays the `--replay` to its end with no window, renderer, audio, settings or control endpoint, the simulation
  /// alone, and ends the run with the replay's verdict as `--exit-at-end` does, which it needs: a check of a recording
  /// that draws nothing. `--fast-forward`, `--record` and `--save-every` go with it; what a window, a bridge or the
  /// settings serve does not.
  #[arg(long)]
  pub headless: bool,
  /// Serves control endpoint requests over standard input and output, as the MCP bridge (`xrf-game-mcp`) starts the
  /// game; input ending quits.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge's `game_attach`, writing `attach.json` to the game directory; a
  /// bridge leaving quits nothing. Ignored with `--mcp`.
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
  /// Recording file of the game `--start` or `--load` begins, created anew: every command with its tick and a state
  /// digest each simulated second, until that game ends. Beside `--replay`, the replay is recorded again to its end
  /// with this build's digests, the way to keep a recording whose digests a change to the state moved.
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
  /// Ends the run at the `--replay`'s end, its exit code the verdict: 0 when every digest matched or the replay was
  /// recorded again, 2 when it parted from its recording; a check that ends itself.
  #[arg(long)]
  pub exit_at_end: bool,
  /// Saves the `--replay`'s state and loads it back in place, in memory, every TICKS ticks to its end: a load that does
  /// not put back the state saved stops the game, its save kept beside the recording, and the replay's digests after
  /// each load tell whether the loaded game steps on as the saved one would. Not with `--record`.
  #[arg(long, value_name = "TICKS")]
  pub save_every: Option<u64>,
  /// Starts the game `--start`, `--load` or `--replay` begins paused at the first tick until `pause off`, the Pause key
  /// or `step`; a replay is then stepped from its start.
  #[arg(long)]
  pub paused: bool,
  /// Whether window keyboard, mouse and gamepads play from the start, `on` unless named. `off` leaves only control
  /// endpoint input, so an agent-driven run holds its pose until `window_input on`; close and resize work either way.
  #[arg(long, value_enum, value_name = "ON|OFF")]
  pub window_input: Option<GameWindowInputArgument>,
  /// Draws the window's frames while it is hidden, covered by others or minimised on macOS, as if it showed, so loads
  /// settle and captures answer wherever it is; nothing of them is presented, and they are drawn at the background
  /// frame rate. The MCP bridge starts the game with it; without it a hidden window draws nothing.
  #[arg(long)]
  pub draw_hidden: bool,
  /// Writes the shaders compiled into the game as `.wgsl` files to the directory named, `gamedata\shaders\xrf` under
  /// the tree without one, and quits: the sources a file of the same path under the tree's `shaders\xrf` overrides.
  #[arg(long, value_name = "DIRECTORY", num_args = 0..=1)]
  pub export_shaders: Option<Option<PathBuf>>,
  /// Per-run setting as a dotted path and value (`view.shadows.resolution=4096`), repeatable, applied in order and
  /// never saved.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
  /// The verb run in place of a game, `help`; none runs the game.
  #[command(subcommand)]
  pub verb: Option<GameVerbArgument>,
}

impl GameArguments {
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

  /// Returns the directory `--export-shaders` writes the game's shaders to, `None` when it is not given.
  ///
  /// # Errors
  ///
  /// Returns an error when it names no directory and no tree is found (`read_tree`).
  pub fn read_shader_export(&self) -> XrfResult<Option<PathBuf>> {
    match &self.export_shaders {
      None => Ok(None),
      Some(Some(directory)) => Ok(Some(directory.clone())),
      Some(None) => Ok(Some(self.read_tree()?.join("gamedata").join("shaders").join("xrf"))),
    }
  }

  /// Returns whether a person is taken to watch the run, so a dialog may wait for them: not for a bridge's child
  /// (`--mcp`), a replay ending the run at its end, a headless run or a shader export, which a tool or a terminal
  /// starts.
  pub fn is_attended(&self) -> bool {
    !self.mcp && !self.exit_at_end && !self.headless && self.export_shaders.is_none()
  }

  /// Returns whether window input plays from the start: `--window-input`, on unless named.
  pub fn read_window_input(&self) -> GameWindowInputArgument {
    self.window_input.unwrap_or_default()
  }

  /// Returns the movement mode every game of the run plays in.
  pub fn read_mode(&self) -> MovementMode {
    match self.mode.unwrap_or_default() {
      GameModeArgument::Fly => MovementMode::Fly,
      GameModeArgument::Walk => MovementMode::Walk,
    }
  }

  /// Returns the game the command line starts at once: `--start`'s spawn with seed, recording and pause, `--load`'s
  /// save on its spawn with recording and pause, or for a replay the recording header's game; `None` when it starts
  /// none.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree is found, the arguments conflict (`check`), the spawn name is no name, or the replay
  /// header or the save does not read.
  pub fn read_start(&self) -> XrfResult<Option<GameLoadRequest>> {
    let tree: PathBuf = self.read_tree()?;

    if let Some(reason) = self.check() {
      return Err(XrfError::invalid(reason));
    }

    // A replay starts what its recording did.
    if let Some(file) = &self.replay {
      let header: GameRecordingHeader = GameReplay::read_header(file)?;

      return Ok(Some(GameLoadRequest {
        tree,
        spawn: header.spawn,
        game: GameLoadSource::New {
          seed: header.seed,
          rules: header.rules,
        },
        mode: header.mode,
        recording: Some(GameRecordingRequest::Replay {
          file: file.clone(),
          record: self.record.clone(),
          is_fast_forward: self.fast_forward,
          is_exit_at_end: self.exit_at_end,
          save_every: self.save_every,
        }),
        is_paused: self.paused,
      }));
    }

    if let Some(file) = &self.load {
      let read: SaveRead = Self::read_save(file)?;
      let spawn: String = read.file.header.origin.spawn.clone();

      if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
        return Err(XrfError::invalid(format!(
          "the save '{}' names no spawn: {reason}",
          file.display()
        )));
      }

      return Ok(Some(GameLoadRequest {
        tree,
        spawn,
        game: GameLoadSource::Saved {
          name: read.file.header.name.clone(),
          read: Arc::new(read),
        },
        mode: self.read_mode(),
        recording: self.record.clone().map(GameRecordingRequest::Record),
        is_paused: self.paused,
      }));
    }

    let Some(spawn) = self.start.clone() else {
      return Ok(None);
    };

    if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
      return Err(XrfError::invalid(reason));
    }

    Ok(Some(GameLoadRequest {
      tree,
      spawn,
      game: GameLoadSource::new_game(self.seed, GameRules::default()),
      mode: self.read_mode(),
      recording: self.record.clone().map(GameRecordingRequest::Record),
      is_paused: self.paused,
    }))
  }

  /// Reads the save file `file` that `--load` opens.
  ///
  /// # Errors
  ///
  /// Returns an error naming the file when it cannot be read or is not a save.
  fn read_save(file: &Path) -> XrfResult<SaveRead> {
    let bytes: Vec<u8> = fs::read(file).map_err(|error| {
      XrfError::io(
        format!("the save '{}' cannot be read: {error}", file.display()),
        error.kind(),
      )
    })?;
    let file: SaveFile = SaveFile::decode(&bytes)
      .map_err(|error| XrfError::invalid(format!("the save '{}' does not read: {error}", file.display())))?;

    Ok(SaveRead {
      file,
      backup_reason: None,
    })
  }

  /// Returns why the start options cannot go together, if so, by the rules the bridge's `game_start` applies
  /// ([`GameLaunchOptions::check`]), so both refuse in the same words.
  pub(crate) fn check(&self) -> Option<String> {
    let replay: Option<Cow<'_, str>> = self.replay.as_ref().map(|file| file.to_string_lossy());
    let record: Option<Cow<'_, str>> = self.record.as_ref().map(|file| file.to_string_lossy());

    GameLaunchOptions {
      is_spawn_named: self.start.is_some(),
      is_load_named: self.load.is_some(),
      is_mode_named: self.mode.is_some(),
      is_seed_named: self.seed.is_some(),
      replay: replay.as_deref(),
      record: record.as_deref(),
      is_paused: self.paused,
      is_fast_forward: self.fast_forward,
      is_exit_at_end: self.exit_at_end,
      save_every: self.save_every,
      is_headless: self.headless,
      is_mcp: self.mcp,
      is_listen: self.listen,
      is_window_input_named: self.window_input.is_some(),
      is_draw_hidden: self.draw_hidden,
      is_preset_named: self.preset.is_some(),
      is_set_named: !self.sets.is_empty(),
      is_export_shaders: self.export_shaders.is_some(),
    }
    .check()
  }
}
