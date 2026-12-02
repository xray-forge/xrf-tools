use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use clap::Parser;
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

/// Game command line: game tree, level, movement mode and per-run settings over the settings file.
#[derive(Clone, Debug, Default, Parser)]
#[command(name = "xrf-game", version, about = "The XRF game")]
pub struct GameArguments {
  /// X-Ray game tree root: unpacked `gamedata` or packed archives.
  #[arg(long)]
  pub root: Option<PathBuf>,
  /// Level name (`zaton`); without one the game lists found levels and exits.
  #[arg(long)]
  pub level: Option<String>,
  /// Serves control endpoint requests over standard input and output, as the MCP bridge (`xrf-game-mcp`) starts the
  /// game; input ending quits.
  #[arg(long)]
  pub mcp: bool,
  /// Listens on a loopback port for the MCP bridge's `game_attach`, writing `attach.json` to the game folder; a bridge
  /// leaving quits nothing. Ignored with `--mcp`.
  #[arg(long)]
  pub listen: bool,
  /// Movement mode, flying by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// Preset used in place of the settings file's.
  #[arg(long)]
  pub preset: Option<GamePreset>,
  /// Simulation seed, so the same seed starts the same game; without it a new one is made and logged.
  #[arg(long)]
  pub seed: Option<u64>,
  /// Recording file, created anew: every command with its tick and a state digest each simulated second.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Recording file to replay on the same tree, ignoring input until its end and logging digest mismatches, then
  /// playing on. Level, seed and mode come from the recording, so naming them or `--record` is refused.
  #[arg(long, value_name = "FILE")]
  pub replay: Option<PathBuf>,
  /// Starts paused at the first tick until `pause off`, Escape or `step`; with `--replay`, steps the recording from its
  /// start.
  #[arg(long)]
  pub paused: bool,
  /// Whether window keyboard, mouse and gamepads play from the start. `off` leaves only control endpoint input, so an
  /// agent-driven run holds its pose until `window_input on`; close and resize work either way.
  #[arg(long, value_enum, value_name = "ON|OFF", default_value_t)]
  pub window_input: GameWindowInputArgument,
  /// Per-run setting as a dotted path and value (`view.shadows.resolution=4096`), repeatable, applied in order and
  /// never saved.
  #[arg(long = "set", value_name = "PATH=VALUE")]
  pub sets: Vec<String>,
}

impl GameArguments {
  /// Returns the requested load: tree, level, seed, mode, recording and pause, or for a replay the tree and the
  /// recording header's session.
  ///
  /// # Errors
  ///
  /// Returns an error when no tree or level is named (listing the tree's levels), the replay arguments conflict
  /// (`check_replay`), or the replay header cannot be read.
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
        GameFileSystem::mount(root)?.list_levels()?.join(", ")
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

  /// Returns why a replay conflicts with `--record`, a level, mode or seed, if it does. Worded as the bridge's
  /// `GameLaunch::check`, which a test holds.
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

  /// Creates a seed from wall clock nanoseconds, the only clock read for a new game.
  fn create_seed() -> u64 {
    SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .map_or(0, |since| since.as_nanos() as u64)
  }
}
