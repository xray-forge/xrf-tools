use clap::Args;

use crate::arguments::game_tree_arguments::GameTreeArguments;

/// Arguments of `time-to-kill`: the guns, the target with its gear, and the report's format.
#[derive(Clone, Debug, PartialEq, Eq, Args)]
pub struct GameTimeToKillArguments {
  /// Gun to shoot with, by the name of its entity. Repeat it for more; without it, every gun.
  #[arg(long = "weapon", value_name = "ENTITY")]
  pub weapons: Vec<String>,
  /// Creature to shoot at, by the name of its entity. The player's by default.
  #[arg(long, value_name = "ENTITY")]
  pub target: Option<String>,
  /// Visual of a stalker to shoot at, whose clothes are part of its model. Without it, a stalker has no clothes.
  #[arg(long, value_name = "NAME")]
  pub visual: Option<String>,
  /// Items that the target wears, with commas between them. Repeat it to weigh more sets. Without it, it wears nothing.
  #[arg(long, value_name = "ENTITIES")]
  pub wearing: Vec<String>,
  /// Weighs the target in nothing and in each outfit and helmet that it can wear, too.
  #[arg(long)]
  pub every_armor: bool,
  /// Zone of the body to hit, by the name of its definition. Repeat it for more; without it, every zone.
  #[arg(long = "zone", value_name = "NAME")]
  pub zones: Vec<String>,
  /// Prints the report as JSON instead of text.
  #[arg(long)]
  pub json: bool,
  /// The game tree.
  #[command(flatten)]
  pub tree: GameTreeArguments,
}
