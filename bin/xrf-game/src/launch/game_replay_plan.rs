use std::num::NonZeroU64;
use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_server::{GameLoadRequest, GameLoadSource, GameRecordingHeader, GameRecordingRequest, GameReplay};

use crate::launch::game_replay_mode::GameReplayMode;

/// A recording the command line replays (`replay` or `verify`): the file, what the replay does beside stepping it, and
/// whether its ticks step back to back, as `verify`'s always do. Its spawn, seed, rules and mode are the recording's,
/// so the plan names none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameReplayPlan {
  /// Recording replayed.
  pub file: PathBuf,
  /// What the replay does beside stepping the recording.
  pub mode: GameReplayMode,
  /// Whether the replay's ticks step back to back rather than each at its instant (`--fast-forward`).
  pub is_fast_forward: bool,
}

impl GameReplayPlan {
  /// Returns the load request of this replay on `tree`: the game its recording's header names, ending the run at the
  /// recording's end when `is_exit_at_end`, held at its first tick when `is_paused`.
  ///
  /// # Errors
  ///
  /// Returns an error when the recording's header does not read.
  pub(crate) fn read_start(&self, tree: PathBuf, is_exit_at_end: bool, is_paused: bool) -> XrfResult<GameLoadRequest> {
    let header: GameRecordingHeader = GameReplay::read_header(&self.file)?;
    let record: Option<PathBuf> = match &self.mode {
      GameReplayMode::RecordAgain(file) => Some(file.clone()),
      GameReplayMode::Compare | GameReplayMode::SaveEvery(_) => None,
    };
    let save_every: Option<u64> = match &self.mode {
      GameReplayMode::SaveEvery(every) => Some(NonZeroU64::get(*every)),
      GameReplayMode::Compare | GameReplayMode::RecordAgain(_) => None,
    };

    Ok(GameLoadRequest {
      tree,
      spawn: header.spawn,
      game: GameLoadSource::New {
        seed: header.seed,
        rules: header.rules,
      },
      mode: header.mode,
      recording: Some(GameRecordingRequest::Replay {
        file: self.file.clone(),
        record,
        is_fast_forward: self.is_fast_forward,
        is_exit_at_end,
        save_every,
      }),
      is_paused,
    })
  }
}
