use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// What `replay` and `verify` both take: the recording, the tree it replays on, and what the replay does beside
/// stepping it. Spawn, seed and mode come from the recording, so neither verb takes them.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameRecordingArguments {
  /// Recording file to replay on the same tree, ignoring input until its end and logging digest mismatches.
  #[arg(value_name = "FILE")]
  pub file: PathBuf,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Records the replay again to its end into this file, created anew, with this build's digests: the way to keep a
  /// recording whose digests a change to the state moved. Not the replayed file.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Saves the replay's state and loads it back in place, in memory, every TICKS ticks to its end: a load that does
  /// not put back the state saved stops the game, its save kept beside the recording, and the replay's digests after
  /// each load tell whether the loaded game steps on as the saved one would. Not with `--record`.
  #[arg(long, value_name = "TICKS")]
  pub save_every: Option<u64>,
}
