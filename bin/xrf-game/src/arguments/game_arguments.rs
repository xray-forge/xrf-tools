use clap::Parser;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_tree_arguments::GameTreeArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::game_window_arguments::GameWindowArguments;

/// Game command line as clap reads it: a verb and its own arguments (`start <spawn>`), or with none the window opening
/// on the menu, taking the tree, the movement mode of every game later started and the window's options. Options of the
/// bare command line never go before a verb, so each verb takes only what its run serves. It is only the declaration;
/// `GameLaunchPlan::read` makes the run of it.
#[derive(Clone, Debug, Default, Parser)]
#[command(
  name = "xrf-game",
  version,
  about = "The XRF game",
  disable_help_subcommand = true,
  args_conflicts_with_subcommands = true,
  subcommand_value_name = "VERB"
)]
pub struct GameArguments {
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
  /// Movement mode of every game the menu's run starts, walking by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
  /// The verb run in place of the menu; none opens the menu.
  #[command(subcommand)]
  pub verb: Option<GameVerbArgument>,
}
