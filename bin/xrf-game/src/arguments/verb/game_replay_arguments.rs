use clap::Args;

use crate::arguments::game_window_arguments::GameWindowArguments;
use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;

/// What `replay <file>` takes: the recording and the window it plays in.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameReplayArguments {
  /// The recording and what the replay does beside stepping it.
  #[command(flatten)]
  pub recording: GameRecordingArguments,
  /// Steps the replay's ticks back to back instead of each at its instant, so reaching a recorded moment takes the
  /// time its steps take rather than the time it was played for; from the replay's end the game plays at its rate.
  #[arg(long)]
  pub fast_forward: bool,
  /// Ends the run at the replay's end, its exit code the verdict: 0 when every digest matched or the replay was
  /// recorded again, 2 when it parted from its recording.
  #[arg(long)]
  pub exit_at_end: bool,
  /// Starts the replay paused at its first tick until `pause off`, the Pause key or `step`, then stepped from its
  /// start.
  #[arg(long)]
  pub paused: bool,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
}
