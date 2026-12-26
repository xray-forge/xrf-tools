use clap::Subcommand;

use crate::arguments::verb::game_console_arguments::GameConsoleArguments;
use crate::arguments::verb::game_export_definition_docs_arguments::GameExportDefinitionDocsArguments;
use crate::arguments::verb::game_export_shaders_arguments::GameExportShadersArguments;
use crate::arguments::verb::game_import_definitions_arguments::GameImportDefinitionsArguments;
use crate::arguments::verb::game_load_arguments::GameLoadArguments;
use crate::arguments::verb::game_replay_arguments::GameReplayArguments;
use crate::arguments::verb::game_start_arguments::GameStartArguments;
use crate::arguments::verb::game_validate_configs_arguments::GameValidateConfigsArguments;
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
  /// Runs console lines from a file or standard input against games with no window, answering on standard output
  ///
  /// Runs console lines from a file or standard input against games with no window, renderer, audio, settings or
  /// endpoint, each once the game settled, printing each line after `> ` and its answer on standard output, which
  /// carries nothing else. Exits 0 at `quit` or at the input's end, its game stopped, and 1 at the first line that
  /// fails, as a run that cannot run does: a line fails when its answer does, or when a game it started or moved does
  /// not load or settle. A command only the window runs answers that this run has none; the saves' commands, that it
  /// keeps none.
  Console(GameConsoleArguments),
  /// Checks the tree's configs with no game, exiting 3 when one fails
  ///
  /// Reads the tree's configs as a new game reads them, with no game, window or settings, and prints every issue on
  /// standard output with the file and line that write the value. Exits 0 when nothing fails, warnings aside, 3
  /// when something does, and 1 when the tree cannot be checked.
  ValidateConfigs(GameValidateConfigsArguments),
  /// Writes the tree's definition files from its X-Ray configs
  ///
  /// Reads the tree's configs with no game, window or settings, and writes a definition file for each sort of thing
  /// they say, telling on standard output what the definitions cannot hold. The files are what to edit from then on.
  /// Refuses, writing nothing, when a file is already there without `--force`, or when the configs give a value the
  /// game does not take.
  ImportDefinitions(GameImportDefinitionsArguments),
  /// Writes the shaders compiled into the game as `.wgsl` files and quits
  ExportShaders(GameExportShadersArguments),
  /// Writes how to write definition files: a page and a commented template for each kind the game reads
  ExportDefinitionDocs(GameExportDefinitionDocsArguments),
  /// Prints this help; with `--json`, the game's description: its command line and console commands, their arguments
  /// and answers as JSON Schema
  Help {
    /// Prints the description as JSON in place of the help
    #[arg(long)]
    json: bool,
  },
}
