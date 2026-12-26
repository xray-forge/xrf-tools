use clap::Parser;

use crate::arguments::game_mode_argument::GameModeArgument;
use crate::arguments::game_tree_arguments::GameTreeArguments;
use crate::arguments::game_verb_argument::GameVerbArgument;
use crate::arguments::game_window_arguments::GameWindowArguments;

/// Game command line as clap reads it: a verb with its own arguments, or none for a window on the menu. Options of the
/// bare command line cannot go before a verb. `GameLaunchPlan::read` turns it into the run.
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
  /// Movement mode of every game started from the menu; walking by default.
  #[arg(long, value_enum)]
  pub mode: Option<GameModeArgument>,
  /// The window, its control endpoint and its settings.
  #[command(flatten)]
  pub window: GameWindowArguments,
  /// The verb run in place of the menu; none opens the menu.
  #[command(subcommand)]
  pub verb: Option<GameVerbArgument>,
}
