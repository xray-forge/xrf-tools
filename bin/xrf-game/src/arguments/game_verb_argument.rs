use clap::Subcommand;

use crate::arguments::verb::game_export_shaders_arguments::GameExportShadersArguments;
use crate::arguments::verb::game_load_arguments::GameLoadArguments;
use crate::arguments::verb::game_replay_arguments::GameReplayArguments;
use crate::arguments::verb::game_start_arguments::GameStartArguments;
use crate::arguments::verb::game_verify_arguments::GameVerifyArguments;

/// A verb the command line runs in place of the menu, each taking only the arguments its run serves.
#[derive(Clone, Debug, PartialEq, Eq, Subcommand)]
pub enum GameVerbArgument {
  /// Starts a new game from a spawn at once, as the console's `start` does
  Start(GameStartArguments),
  /// Opens a game from a save file at once, as the saves window opens one with no game running
  Load(GameLoadArguments),
  /// Replays a recording in the window, then plays on unless told to end at its end
  Replay(GameReplayArguments),
  /// Replays a recording to its end with no window, renderer, audio, settings or control endpoint, fast-forwarded,
  /// the exit code its verdict
  Verify(GameVerifyArguments),
  /// Writes the shaders compiled into the game as `.wgsl` files and quits
  ExportShaders(GameExportShadersArguments),
  /// Prints this help; with `--json`, the game's description: its command line and console commands, their arguments
  /// and answers as JSON Schema
  Help {
    /// Prints the description as JSON in place of the help
    #[arg(long)]
    json: bool,
  },
}
