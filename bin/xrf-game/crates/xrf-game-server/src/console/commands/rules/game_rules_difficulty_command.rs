use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{DifficultyChoice, DifficultyCommand, GameCommandKind, GameWorldCommand};

use crate::console::commands::rules::game_rules_command::GameRulesCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::rules::game_rules_difficulty_read::GameRulesDifficultyRead;
use crate::read::rules::game_rules_read::GameRulesRead;

/// Arguments of `rules difficulty`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameRulesDifficultyArguments {
  /// Difficulty of the running game, by the name of its definition; every one of them by default
  pub(crate) difficulty: Option<String>,
  /// Preset to play from the next tick, or the path of a value to set when one follows; shows the difficulty by default
  pub(crate) preset: Option<String>,
  /// Value to set by hand over the preset, written as in a definition
  pub(crate) value: Option<String>,
}

/// `rules difficulty [difficulty] [preset] [value]`: shows the difficulties of the running game or the values of one,
/// picks a preset, as X-Ray's `g_game_difficulty`, or sets one value by hand. A change goes through the loop, so it is
/// recorded, and refused during replays.
///
/// Difficulties belong to the game and its saves, not to the player's settings. A new game takes its own from `start`.
pub(crate) struct GameRulesDifficultyCommand;

impl GameRulesDifficultyCommand {
  /// Refusal of a preset or a value given by name without its difficulty.
  const NO_DIFFICULTY_NAMED: &'static str = "A preset or a value needs the difficulty it is of";

  /// Refusal of a value given by name without its path.
  const NO_PATH: &'static str = "A value needs its path, which stands in place of the preset";

  /// Returns the line that shows the `choice` of `difficulty`, as `rules difficulty gameplay = veteran`.
  pub(crate) fn describe_choice(difficulty: &str, choice: &DifficultyChoice) -> String {
    format!("{} {difficulty} = {choice}", Self::signature().format_name())
  }
}

impl CommandDeclaration for GameRulesDifficultyCommand {
  const NAME: &'static str = "difficulty";
  const GROUP: Option<&'static str> = Some(GameRulesCommand::NAME);
  const ABOUT: &'static str = "shows the difficulties of the running game or the values of one, picks its preset, as \
    X-Ray's g_game_difficulty, or sets one of its values by hand. A preset drops the values set by hand, and saves keep \
    both";

  type Availability = Release;
  type Arguments = GameRulesDifficultyArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameRulesDifficultyCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameRulesDifficultyArguments) -> ConsoleReply {
    let GameRulesDifficultyArguments {
      difficulty,
      preset,
      value,
    } = arguments;
    let (command, done): (DifficultyCommand, String) = match (difficulty, preset, value) {
      (None, None, None) => return line.ask(GameRulesRead),
      (Some(difficulty), None, None) => return line.ask(GameRulesDifficultyRead { difficulty }),
      (None, ..) => return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_DIFFICULTY_NAMED)),
      (Some(_), None, Some(_)) => return ConsoleReply::Now(ConsoleAnswer::fail(Self::NO_PATH)),
      (Some(difficulty), Some(preset), None) => {
        let done: String = Self::describe_choice(&difficulty, &DifficultyChoice::new(preset.clone()));

        (DifficultyCommand::SetPreset { difficulty, preset }, done)
      }
      (Some(difficulty), Some(path), Some(value)) => {
        let done: String = format!("{} {difficulty} {path} = {value}", Self::signature().format_name());

        (
          DifficultyCommand::SetValue {
            difficulty,
            path,
            value,
          },
          done,
        )
      }
    };

    line.send(
      GameCommandKind::World(GameWorldCommand::ChangeDifficulty(command)),
      &done,
    )
  }
}
