use std::num::NonZeroU64;
use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_game_server::{GameLoadRequest, GameLoadSource, GameRecordingHeader, GameRecordingRequest, GameReplay};

use crate::launch::game_replay_mode::GameReplayMode;

/// Replay of a recording (`replay` or `verify`). The recording gives the spawn, seed, rules, loadout and
/// mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameReplayPlan {
  /// Recording file.
  pub file: PathBuf,
  /// Work done beside stepping the recording.
  pub mode: GameReplayMode,
  /// Whether ticks step back to back instead of at the game's rate: `--fast-forward`, and always for `verify`.
  pub is_fast_forward: bool,
}

impl GameReplayPlan {
  /// Returns the load request of this replay on `tree`, with the game that the recording's header names. The run ends
  /// with the recording when `is_exit_at_end`, and starts held when `is_paused`.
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
        loadout: header.loadout,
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
