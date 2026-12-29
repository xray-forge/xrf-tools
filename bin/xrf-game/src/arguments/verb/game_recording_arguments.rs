use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments common to `replay` and `verify`: the recording, its tree, and the work done beside stepping it. The
/// recording gives the new game, seed and mode.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameRecordingArguments {
  /// Recording to replay, on the tree it was made with. Input is ignored until the replay ends, and digest mismatches
  /// are logged.
  #[arg(value_name = "FILE")]
  pub file: PathBuf,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Records the replay again, to its end, into this file, created anew, with this build's digests.
  ///
  /// Use it to keep a recording whose digests changed with the state. The file must not be the replayed one.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Saves the replay's state in memory every TICKS ticks and loads it back in place.
  ///
  /// A load that does not restore the saved state stops the game and keeps the save beside the recording. The digests
  /// after each load show whether the loaded game continues as the saved one would. Cannot be used with `--record`.
  #[arg(long, value_name = "TICKS")]
  pub save_every: Option<u64>,
}
