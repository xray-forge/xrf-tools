use serde::{Deserialize, Serialize};
use serde_json::Value;
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::commands::rules::game_rules_command::GameRulesCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::rules::game_rules_difficulty_read::GameRulesDifficultyRead;

/// Arguments of `rules difficulty`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameRulesDifficultyArguments {
  /// Difficulty of the running game from the next tick; shows the current one by default
  #[argument(choice)]
  pub(crate) difficulty: Option<Difficulty>,
}

/// `rules difficulty [difficulty]`, X-Ray's `g_game_difficulty`: shows the difficulty of the running game, or sets it.
/// A change goes through the loop, so it is recorded, and refused during replays.
///
/// The difficulty belongs to the game and its saves, not to the player's settings. A new game takes its own from
/// `start`.
pub struct GameRulesDifficultyCommand;

impl GameRulesDifficultyCommand {
  /// Returns the console name of `difficulty`, as `veteran`.
  pub fn name_value(difficulty: Difficulty) -> String {
    match serde_json::to_value(difficulty) {
      Ok(Value::String(name)) => name,
      _ => format!("{difficulty:?}"),
    }
  }

  /// Returns the line that shows `difficulty`, as `rules difficulty = veteran`.
  pub(crate) fn describe_value(difficulty: Difficulty) -> String {
    format!("{} = {}", Self::signature().format_name(), Self::name_value(difficulty))
  }
}

impl CommandDeclaration for GameRulesDifficultyCommand {
  const NAME: &'static str = "difficulty";
  const GROUP: Option<&'static str> = Some(GameRulesCommand::NAME);
  const ABOUT: &'static str = "shows or sets the difficulty of the running game, as X-Ray's g_game_difficulty. It \
    changes the hit power of the player's shots and the item counts of dead stalkers, and saves keep it";

  type Availability = Release;
  type Arguments = GameRulesDifficultyArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameRulesDifficultyCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameRulesDifficultyArguments) -> ConsoleReply {
    match arguments.difficulty {
      None => line.ask(GameRulesDifficultyRead),
      Some(difficulty) => line.send(
        GameCommandKind::World(GameWorldCommand::SetDifficulty(difficulty)),
        &Self::describe_value(difficulty),
      ),
    }
  }
}
