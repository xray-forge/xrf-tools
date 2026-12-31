use clap::Subcommand;

use crate::arguments::verb::game_console_arguments::GameConsoleArguments;
use crate::arguments::verb::game_export_schemas_arguments::GameExportSchemasArguments;
use crate::arguments::verb::game_export_shaders_arguments::GameExportShadersArguments;
use crate::arguments::verb::game_import_xray_definitions_arguments::GameImportXrayDefinitionsArguments;
use crate::arguments::verb::game_load_arguments::GameLoadArguments;
use crate::arguments::verb::game_replay_arguments::GameReplayArguments;
use crate::arguments::verb::game_run_scenarios_arguments::GameRunScenariosArguments;
use crate::arguments::verb::game_start_arguments::GameStartArguments;
use crate::arguments::verb::game_time_to_kill_arguments::GameTimeToKillArguments;
use crate::arguments::verb::game_validate_configs_arguments::GameValidateConfigsArguments;
use crate::arguments::verb::game_verify_arguments::GameVerifyArguments;

/// Verb of the command line, with only the arguments that its run uses.
#[derive(Clone, Debug, PartialEq, Eq, Subcommand)]
pub enum GameVerbArgument {
  /// Starts a new game without opening the menu, as the console's `start` does
  Start(GameStartArguments),
  /// Opens a game from a save file without opening the menu
  Load(GameLoadArguments),
  /// Replays a recording in the window, then plays on unless `--exit-at-end` is given
  Replay(GameReplayArguments),
  /// Replays a recording without a window and gives the verdict as the exit code
  ///
  /// The replay runs fast-forwarded to its end, with no renderer, audio, settings or control endpoint. Exits 0 when
  /// every digest matched or the replay was recorded again, 2 when the replay differed from its recording, and 1 when
  /// it could not be checked.
  Verify(GameVerifyArguments),
  /// Runs console lines from a file or standard input against games without a window
  ///
  /// Each line runs once the game has settled. Standard output carries only the lines, each after `> `, and their
  /// answers. The run has no renderer, audio, settings or control endpoint.
  ///
  /// Exits 0 at `quit` or at the end of the input, after stopping its game. Exits 1 when the run cannot start and at
  /// the first line that fails: its answer is a failure, or a game it started or moved does not load or settle.
  /// Commands that need a window answer that this run has none.
  Console(GameConsoleArguments),
  /// Plays the scenarios of files without a window, and exits 2 when one fails
  ///
  /// A scenario is a definition: a new game, the actions to run in it, and what must be true at which tick. Each is
  /// played as fast as it goes, then again from a save of its first tick, saved and loaded on the way, and both plays
  /// must go the same.
  ///
  /// Exits 0 when every scenario passed, 2 when one failed or its game did not open, and 1 when none could be run.
  RunScenarios(GameRunScenariosArguments),
  /// Checks the tree's configs without starting a game, and exits 3 when one fails
  ///
  /// Reads the configs as a new game does, and prints every issue on standard output with the file and line of the
  /// value. Exits 0 when nothing fails, even with warnings, 3 when something fails, and 1 when the tree cannot be
  /// checked.
  ValidateConfigs(GameValidateConfigsArguments),
  /// Prints how many shots and seconds each gun takes to kill, by round, armour and body zone
  ///
  /// Reads the definitions and starts no game. Two numbers are of the zone's weakest and strongest bone, and `+1r` is a
  /// reload on the way, whose time does not count.
  ///
  /// Weighs each shot at the muzzle of a new gun with nothing fitted, with every pellet hitting, on an unhurt target in
  /// new gear. Leaves out distance, wear, bleeding, difficulty and scripts, and all that fires no bullets: grenades,
  /// launchers and knives.
  TimeToKill(GameTimeToKillArguments),
  /// Writes the tree's definition files and models from its X-Ray files
  ///
  /// Writes a definition file for each kind of object in the configs, and the settings of the sounds as rules. Turns
  /// the models and motion banks under `meshes` into glTF files in `models` beside DIRECTORY, which the game draws in
  /// place of the X-Ray ones, unless there are some already or DIRECTORY is not named `definitions`. Prints what the
  /// written files cannot hold. Edit the written files from then on. Fails and writes nothing when a definition file
  /// already exists without `--force`, or when the configs hold a value the game does not accept.
  ImportXrayDefinitions(GameImportXrayDefinitionsArguments),
  /// Writes the shaders compiled into the game as `.wgsl` files and quits
  ExportShaders(GameExportShadersArguments),
  /// Writes the schemas of the definitions this build reads as `.schema.ltx` files and quits
  ///
  /// Writes a file for each kind of definition, with the type, the limits and the description of every field.
  /// Replaces the files it writes and leaves others, such as that of a kind the game no longer has.
  ExportSchemas(GameExportSchemasArguments),
  /// Prints this help or, with `--json`, a description of the game
  ///
  /// The description holds the command line and the console commands, with their arguments and answers as JSON Schema.
  Help {
    /// Prints the description as JSON in place of the help
    #[arg(long)]
    json: bool,
  },
}
