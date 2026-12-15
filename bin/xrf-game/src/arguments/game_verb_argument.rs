use clap::Subcommand;

/// A verb the command line runs in place of a game, answering before the log, the crash handler or anything else of a
/// run starts.
#[derive(Clone, Debug, PartialEq, Eq, Subcommand)]
pub enum GameVerbArgument {
  /// Prints this help; with `--json`, the game's description: its command line and console commands, their arguments
  /// and answers as JSON Schema
  Help {
    /// Prints the description as JSON in place of the help
    #[arg(long)]
    json: bool,
  },
}
