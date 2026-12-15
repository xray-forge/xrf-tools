use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameFileSystem, GameLoadSource, GameRules};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `start` takes: the spawn to start from and the seed of its random draws.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameStartArguments {
  /// A spawn of the tree's spawns directory, by its name
  #[argument(supplied = GameStartCommand::SPAWNS)]
  pub(crate) spawn: String,
  /// The seed every random draw is keyed by; from the clock unless given
  pub(crate) seed: Option<u64>,
}

/// `start <spawn> [seed]`, as X-Ray's `start`: asks play to start a new game from a spawn, stopping any before,
/// answering the seed it plays. Shipping, as the menu's Start and New game run it.
pub(crate) struct GameStartCommand;

impl GameStartCommand {
  /// The supplied list of the tree's spawns, which the console lists none of yet, so a spawn's name is play's to
  /// check.
  pub(crate) const SPAWNS: &'static str = "spawns";

  /// Spawn the menu's Start and New game start from.
  pub(crate) const MENU_SPAWN: &'static str = "all";
}

impl CommandDeclaration for GameStartCommand {
  const NAME: &'static str = "start";
  const ABOUT: &'static str = "starts a new game from a spawn of the tree's spawns directory, as all, on its actor's \
    level, stopping any game before; the seed keys every random draw, from the clock unless given";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = GameStartArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStartCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameStartArguments) -> ConsoleReply {
    let GameStartArguments { spawn, seed } = arguments;

    if let Some(reason) = GameFileSystem::check_spawn_name(&spawn) {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!("No game was started: {reason}")));
    }

    let seed: u64 = seed.unwrap_or_else(GameLoadSource::create_seed);
    let game: GameLoadSource = GameLoadSource::New {
      seed,
      rules: GameRules::default(),
    };
    let answer: String = format!("Starting a new game from spawn '{spawn}' with seed {seed}");

    state.effects.push(GameConsoleEffect::Start { spawn, game });

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![answer]))
  }
}
