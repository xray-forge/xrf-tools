use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `spawn` takes: the section of the creature to create.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSpawnArguments {
  /// The monster's or stalker's section
  pub(crate) section: String,
}

/// `spawn <section>`, X-Ray's `g_spawn`: creates a monster or stalker online ahead of the player through the loop,
/// recorded and refused during replays.
pub(crate) struct GameSpawnCommand;

impl CommandDeclaration for GameSpawnCommand {
  const NAME: &'static str = "spawn";
  const ABOUT: &'static str = "creates a monster or stalker of the section online 4 m ahead of the player, at full \
    health, a stalker with a specific character and its supplies; recorded and replayed, so refused during a replay";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameSpawnArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameSpawnCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameSpawnArguments) -> ConsoleReply {
    let done: String = format!("Spawned [{}]", arguments.section);

    state.send(
      GameCommand::World(GameWorldCommand::Spawn(xrf_game_state::GameSpawnCommand {
        section: arguments.section,
      })),
      &done,
    )
  }
}
