use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandRefusal, CommandValues};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_state::{GameFileSystem, GameLoadSource, GameRules};

use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `start` takes: the spawn to start from, the seed of its random draws and the difficulty it is played at.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameStartArguments {
  /// A spawn of the tree's spawns directory, by its name
  #[argument(supplied = GameStartCommand::SPAWNS)]
  pub(crate) spawn: String,
  /// The seed every random draw is keyed by; from the clock unless given
  pub(crate) seed: Option<u64>,
  /// The difficulty the new game is played at, which its saves keep; stalker unless given
  #[argument(choice)]
  pub(crate) difficulty: Option<Difficulty>,
}

impl GameStartArguments {
  /// Returns the rules the new game is played by: its difficulty, the stalker's unless given.
  pub(crate) fn get_rules(&self) -> GameRules {
    GameRules {
      difficulty: self.difficulty.unwrap_or_default(),
    }
  }
}

/// `start <spawn> [seed] [difficulty]`, as X-Ray's `start`: asks play to start a new game from a spawn, stopping any
/// before, answering the seed and difficulty it plays. Shipping, as the menu's Start and New game run it. A difficulty
/// alone passes over the seed (`start all veteran`), as an optional word another argument takes does.
pub(crate) struct GameStartCommand;

impl GameStartCommand {
  /// The supplied list of the tree's spawns, which the console lists none of yet, so a spawn's name is play's to
  /// check.
  pub(crate) const SPAWNS: &'static str = "spawns";

  /// Spawn the menu's Start and New game start from.
  pub(crate) const MENU_SPAWN: &'static str = "all";

  /// Reads `words`, the values of a `start` the game's command line names, as a console line's words after `start`,
  /// so the command line and the console take the same words, a difficulty alone passing over the seed.
  ///
  /// # Errors
  ///
  /// Refuses, in the console's words, what the console's `start` refuses of the same line.
  pub(crate) fn read_words(words: &[&str]) -> Result<GameStartArguments, CommandRefusal> {
    Self::read_arguments(&CommandValues::read_words(&Self::signature(), &words.join(" "))?)
  }
}

impl CommandDeclaration for GameStartCommand {
  const NAME: &'static str = "start";
  const ABOUT: &'static str = "starts a new game from a spawn of the tree's spawns directory, as all, on its actor's \
    level, stopping any game before; the seed keys every random draw, from the clock unless given, and the game plays \
    at the difficulty given, stalker unless given";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameStartArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStartCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameStartArguments) -> ConsoleReply {
    let rules: GameRules = arguments.get_rules();
    let GameStartArguments { spawn, seed, .. } = arguments;

    if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!("No game was started: {reason}")));
    }

    let seed: u64 = seed.unwrap_or_else(GameLoadSource::create_seed);
    let answer: String = format!(
      "Starting a new game from spawn '{spawn}' with seed {seed} at difficulty {}",
      GameRulesDifficultyCommand::name_value(rules.difficulty)
    );
    let game: GameLoadSource = GameLoadSource::New { seed, rules };

    state.effects.push(GameConsoleEffect::Start { spawn, game });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
