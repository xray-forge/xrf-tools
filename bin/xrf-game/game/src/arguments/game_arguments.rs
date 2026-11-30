use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;
use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementMode;
use xrf_game_settings::GamePreset;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_window_input_argument::GameWindowInputArgument;
use crate::host::game_tree::GameTree;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

/// What the game is started with: the game tree and level to play, how the player moves, and the settings for this run
/// over its settings file.
#[derive(Clone, Debug, Default, Parser)]
#[command(name = "xrf-game", version, about = "The XRF game")]
pub struct GameArguments {
  /// The X-Ray game tree to play: its root folder, unpacked `gamedata` or packed archives, as the tools mount it.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// The level to open, by its name in the tree (`zaton`); without one the game lists the levels it found and exits.
  #[arg(long)]
  pub level: Option<String>,
  /// Takes the control endpoint's requests on standard input and answers on standard output, as the MCP bridge
  /// (`xrf-game-mcp`) starts the game; its input ending quits the game.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge to attach to this game, started by hand, its `game_attach` tool
  /// reading how from `attach.json` in the game's own folder; a bridge leaving quits nothing. Ignored with `--mcp`.
  #[arg(long)]
  pub listen: bool,
  /// How the player moves, flying unless given.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// The preset to start from in place of the settings file's.
  #[arg(long)]
  pub preset: Option<GamePreset>,
  /// The new game's seed, every random draw of the simulation keyed by it, so the same seed starts the same game; a
  /// new one each run without it, logged so a run can be repeated.
  #[arg(long)]
  pub seed: Option<u64>,
  /// Records the session to this file, made anew: every command with the tick that took it and a digest of the
  /// game's state each simulated second, which `--replay` steps again.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Steps the session recorded in this file again, on the same tree, taking no input until its end and logging
  /// whether the state followed the recording's digests; then plays on. The level, seed and mode are the recording's,
  /// so naming any of them, or `--record`, beside it is refused, as the bridge's `game_start` refuses it.
  #[arg(long, value_name = "FILE")]
  pub replay: Option<PathBuf>,
  /// Starts the game paused at its first tick, drawing on, until `pause off` or Escape lets it run or `step` runs it a
  /// number of ticks: with `--replay`, a recording is stepped through from its start.
  #[arg(long)]
  pub paused: bool,
  /// Whether the window's keyboard, mouse and gamepads play from the start: `off` leaves only the control endpoint's
  /// input playing, so a run an agent drives holds its pose whatever reaches the focused window, until the console's
  /// `window_input on` gives them back. The window's close and resize work either way.
  #[arg(long, value_enum, value_name = "ON|OFF", default_value_t)]
  pub window_input: GameWindowInputArgument,
  /// One setting for this run, its dotted path and value, as `view.shadows.resolution=4096`; repeated for several,
  /// applied over the settings file in order and never written back.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
}

impl GameArguments {
  /// The load the command line asks for: its tree and level, a new game keyed by its seed or by one made now, how the
  /// player moves, the recording the session is written to, and whether it starts paused; or, for a replay, its tree,
  /// what the recording's header says the session opened, and whether it starts paused.
  ///
  /// # Errors
  ///
  /// Returns why it asks for none: no tree named, no level, then with the levels the tree holds, a replay named with
  /// what it takes from its recording or with a recording to write (`check_replay`), or a recording to replay whose
  /// header does not read.
  pub fn read_request(&self) -> XrfResult<GameLoadRequest> {
    let Some(root) = &self.root else {
      return Err(XrfError::new_invalid_error(
        "name the game tree to play with --root <path> and its level with --level <name>",
      ));
    };

    if let Some(reason) = self.check_replay() {
      return Err(XrfError::new_invalid_error(reason));
    }

    // A replay opens what its recording did.
    if let Some(file) = &self.replay {
      let header: GameRecordingHeader = GameReplay::read_header(file)?;

      return Ok(GameLoadRequest {
        tree: root.clone(),
        level: header.level,
        game: GameLoadSource::New { seed: header.seed },
        mode: header.mode,
        recording: Some(GameRecordingRequest::Replay(file.clone())),
        is_paused: self.paused,
      });
    }

    let Some(level) = self.level.clone() else {
      return Err(XrfError::new_invalid_error(format!(
        "name the level to play with --level <name>: the tree has {}",
        GameTree::mount(root)?.list_levels()?.join(", ")
      )));
    };

    Ok(GameLoadRequest {
      tree: root.clone(),
      level,
      game: GameLoadSource::New {
        seed: self.seed.unwrap_or_else(Self::create_seed),
      },
      mode: match self.mode.unwrap_or_default() {
        GameModeArgument::Fly => MovementMode::Fly,
        GameModeArgument::Walk => MovementMode::Walk,
      },
      recording: self.record.clone().map(GameRecordingRequest::Record),
      is_paused: self.paused,
    })
  }

  /// Why a replay cannot be started so, none where it can or none is asked: one with a recording to write, or naming a
  /// level, mode or seed, which it takes from its recording. Worded as the bridge's `game_start` refuses the same
  /// (`GameLaunch::check`), which a test holds.
  pub(crate) fn check_replay(&self) -> Option<String> {
    self.replay.as_ref()?;

    if self.record.is_some() {
      return Some(String::from(
        "'replay' and 'record' cannot go together: a replay steps a recording again; record in a start of its own",
      ));
    }

    [
      ("level", self.level.is_some()),
      ("mode", self.mode.is_some()),
      ("seed", self.seed.is_some()),
    ]
    .into_iter()
    .find(|(_, is_named)| *is_named)
    .map(|(name, _)| {
      format!("'{name}' cannot go with 'replay': a replay takes its level, seed and mode from its recording")
    })
  }

  /// A seed for a run that names none: the wall clock's nanoseconds, the one place a new game reads it.
  fn create_seed() -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| since.as_nanos() as u64)
  }
}
