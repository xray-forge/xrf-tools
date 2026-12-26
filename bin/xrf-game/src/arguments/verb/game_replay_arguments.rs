use clap::Args;

use crate::arguments::game_window_arguments::GameWindowArguments;
use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;

/// Arguments of `replay <file>`: the recording and its window.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameReplayArguments {
  /// The recording and what the replay does beside stepping it.
  #[command(flatten)]
  pub recording: GameRecordingArguments,
  /// Steps the replay as fast as it can instead of at its recorded pace, without sounds or shot flashes. After the
  /// replay ends, the game plays at its normal rate.
  #[arg(long)]
  pub fast_forward: bool,
  /// Ends the run when the replay ends, with the verdict as the exit code: 0 when every digest matched or the replay
  /// was recorded again, 2 when it differed from its recording.
  #[arg(long)]
  pub exit_at_end: bool,
  /// Starts the replay paused at its first tick, until `pause off`, the Pause key or `step`.
  #[arg(long)]
  pub paused: bool,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
}
