use clap::Args;

use crate::arguments::verb::game_recording_arguments::GameRecordingArguments;

/// Arguments of `verify <file>`: the recording alone, since the run has no window, bridge or settings.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameVerifyArguments {
  /// The recording and what the replay does beside stepping it.
  #[command(flatten)]
  pub recording: GameRecordingArguments,
}
