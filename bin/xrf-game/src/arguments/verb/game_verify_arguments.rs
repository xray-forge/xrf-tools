use clap::Args;

use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;

/// What `verify <file>` takes: the recording alone, replayed fast-forwarded to its end by the simulation with nothing
/// presenting it, so it takes nothing a window, a bridge or the settings serve.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameVerifyArguments {
  /// The recording and what the replay does beside stepping it.
  #[command(flatten)]
  pub recording: GameRecordingArguments,
}
