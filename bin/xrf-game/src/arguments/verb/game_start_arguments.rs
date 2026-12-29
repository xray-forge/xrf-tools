use std::path::PathBuf;

use clap::Args;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_tree_arguments::GameTreeArguments;
use crate::arguments::game_window_arguments::GameWindowArguments;

/// Arguments of `start [seed]`. The seed is read as the word of the console's `start`, and each option as the argument
/// it takes by name (`GameLaunchPlan::read`).
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameStartArguments {
  /// Simulation seed. The same seed starts the same game; without one, a new seed is made and logged.
  #[arg(value_name = "SEED")]
  pub seed: Option<String>,
  /// Definition of the new game, which gives what the command line leaves out; the one named `default` without it.
  #[arg(long, value_name = "NEW_GAME")]
  pub game: Option<String>,
  /// Entity to play, a creature of the type actor, in place of the one placed.
  #[arg(long, value_name = "ACTOR")]
  pub actor: Option<String>,
  /// Loadout the player starts with, by the name of its definition, in place of its entity's own.
  #[arg(long, value_name = "LOADOUT")]
  pub loadout: Option<String>,
  /// Preset of a difficulty, as `gameplay:veteran`, kept in the game's saves. May be repeated, once for each
  /// difficulty. A difficulty not named is at the new game's own preset, else at its default one.
  #[arg(long, value_name = "DIFFICULTY:PRESET")]
  pub difficulty: Vec<String>,
  /// Fact the game starts with, as `fact` or `fact:value`. May be repeated.
  #[arg(long, value_name = "FACT")]
  pub fact: Vec<String>,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Records the game to this file, created anew, until the game ends: every command with its tick, and a state digest
  /// each simulated second.
  #[arg(long, value_name = "FILE")]
  pub record: Option<PathBuf>,
  /// Starts the game paused at its first tick, until `pause off`, the Pause key or `step`.
  #[arg(long)]
  pub paused: bool,
  /// Movement mode of every game the run starts; walking by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
}
