use serde::{Deserialize, Serialize};
use serde_json::Value;
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::commands::rules::game_rules_command::GameRulesCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::rules::game_rules_difficulty_read::GameRulesDifficultyRead;

/// What `rules difficulty` takes: the difficulty to play at, shown with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameRulesDifficultyArguments {
  /// The difficulty the running game plays at from the next tick; shown with none
  #[argument(choice)]
  pub(crate) difficulty: Option<Difficulty>,
}

/// `rules difficulty [difficulty]`, a verb of the rules group and X-Ray's `g_game_difficulty`: shows the difficulty
/// the running game plays at, or sets it through the loop, recorded, refused during replays and kept by the game's
/// next save. A difficulty is the game's, never the player's settings': a new game takes its own from `start`.
pub(crate) struct GameRulesDifficultyCommand;

impl GameRulesDifficultyCommand {
  /// Returns the name a line gives `difficulty` (`veteran`), the one serde reads it by.
  pub(crate) fn name_value(difficulty: Difficulty) -> String {
    match serde_json::to_value(difficulty) {
      Ok(Value::String(name)) => name,
      _ => format!("{difficulty:?}"),
    }
  }

  /// Returns the line showing that the game plays at `difficulty` (`rules difficulty = veteran`).
  pub(crate) fn describe_value(difficulty: Difficulty) -> String {
    format!("{} = {}", Self::signature().format_name(), Self::name_value(difficulty))
  }
}

impl CommandDeclaration for GameRulesDifficultyCommand {
  const NAME: &'static str = "difficulty";
  const GROUP: Option<&'static str> = Some(GameRulesCommand::NAME);
  const ABOUT: &'static str = "shows or sets the running game's difficulty, which its saves keep, as X-Ray's \
    g_game_difficulty: the hit power of the player's shots and the counts of a dead stalker's drops";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameRulesDifficultyArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameRulesDifficultyCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameRulesDifficultyArguments) -> ConsoleReply {
    match arguments.difficulty {
      None => state.ask(GameRulesDifficultyRead),
      Some(difficulty) => state.send(
        GameCommand::World(GameWorldCommand::SetDifficulty(difficulty)),
        &Self::describe_value(difficulty),
      ),
    }
  }
}
