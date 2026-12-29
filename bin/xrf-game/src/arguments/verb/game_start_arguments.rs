use std::path::PathBuf;

use clap::Args;
use clap::builder::PossibleValuesParser;
use xrf_game_command::CommandKind;
use xrf_game_contract::Difficulty;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_tree_arguments::GameTreeArguments;
use crate::arguments::game_window_arguments::GameWindowArguments;

/// Arguments of `start [spawn] [seed] [difficulty]`, read as the words of the console's `start`
/// (`GameLaunchPlan::read`). A difficulty may therefore follow the spawn without a seed (`start all veteran`).
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameStartArguments {
  /// Name of the spawn to start from, such as `all` for `spawns\all.spawn`. The game starts on the level of the spawn's
  /// actor. Without one, it is the new game's own, `all` by default.
  #[arg(value_name = "SPAWN")]
  pub spawn: Option<String>,
  /// Simulation seed. The same seed starts the same game; without one, a new seed is made and logged.
  #[arg(value_name = "SEED")]
  pub seed: Option<String>,
  /// Difficulty of the new game, kept in its saves. Without one, it is the new game's own, stalker by default.
  #[arg(
    value_name = "DIFFICULTY",
    value_parser = PossibleValuesParser::new(CommandKind::of_choice::<Difficulty>().list_values()),
    ignore_case = true
  )]
  pub difficulty: Option<String>,
  /// Definition of the new game, which gives what the command line leaves out; the one named `default` without it.
  #[arg(long, value_name = "NEW_GAME")]
  pub game: Option<String>,
  /// Section of the creature to play, one defined as an actor, in place of the spawn's own.
  #[arg(long, value_name = "ACTOR")]
  pub actor: Option<String>,
  /// Loadout the player starts with, by the name of its definition, in place of its creature's own.
  #[arg(long, value_name = "LOADOUT")]
  pub loadout: Option<String>,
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
