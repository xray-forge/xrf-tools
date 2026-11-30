use std::time::{SystemTime, UNIX_EPOCH};

use xrf_error::{XrfError, XrfResult};
use xrf_game_movement::MovementMode;

use crate::arguments::game_arguments::GameArguments;
use crate::arguments::game_mode_argument::GameModeArgument;
use crate::host::game_tree::GameTree;
use crate::record::game_recording_header::GameRecordingHeader;
use crate::record::game_replay::GameReplay;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;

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
