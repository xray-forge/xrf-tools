use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandRefusal, CommandValues, Release};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_state::GameRules;

use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::host::game_file_system::GameFileSystem;
use crate::session::game_load_source::GameLoadSource;

/// Arguments of `start`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameStartArguments {
  /// Name of a spawn in the tree's spawns directory
  #[argument(supplied = GameStartCommand::SPAWNS)]
  pub spawn: String,
  /// Seed of every random draw; from the clock by default
  pub seed: Option<u64>,
  /// Difficulty of the new game, kept in its saves; stalker by default
  #[argument(choice)]
  pub difficulty: Option<Difficulty>,
}

impl GameStartArguments {
  /// Returns the rules of the new game; the difficulty is stalker unless given.
  pub fn get_rules(&self) -> GameRules {
    GameRules {
      difficulty: self.difficulty.unwrap_or_default(),
    }
  }
}

/// `start <spawn> [seed] [difficulty]`, X-Ray's `start`: requests a new game from a spawn, which stops the running one,
/// and answers with its seed and difficulty. Available in release runs.
///
/// The seed may be left out before a difficulty, as in `start all veteran`.
pub struct GameStartCommand;

impl GameStartCommand {
  /// Name of the list of the tree's spawns. The console supplies no such list, so the server checks the name.
  pub(crate) const SPAWNS: &'static str = "spawns";

  /// Spawn the menu's Start and New game use.
  pub const MENU_SPAWN: &'static str = "all";

  /// Reads the values of a `start` option on the game's command line with the console's own parser, so both take the
  /// same words.
  ///
  /// # Errors
  ///
  /// Returns the console's refusal of the same words.
  pub fn read_words(words: &[&str]) -> Result<GameStartArguments, CommandRefusal> {
    Self::read_arguments(&CommandValues::read_words(&Self::signature(), &words.join(" "))?)
  }
}

impl CommandDeclaration for GameStartCommand {
  const NAME: &'static str = "start";
  const ABOUT: &'static str = "starts a new game from a spawn in the tree's spawns directory, such as all, on the \
    level of its actor. It stops any running game. The seed determines every random draw and comes from the clock by \
    default. The difficulty is stalker by default";

  type Availability = Release;
  type Arguments = GameStartArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStartCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameStartArguments) -> ConsoleReply {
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
    let game: GameLoadSource = GameLoadSource::new_game(Some(seed), rules);

    line.effects.push(GameServerEffect::Start { spawn, game });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
