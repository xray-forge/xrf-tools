use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::EntityName;
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `spawn`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameSpawnArguments {
  /// Entity of the monster or stalker, such as stalker_bandit
  pub(crate) entity: String,
}

/// `spawn <entity>`, X-Ray's `g_spawn`: creates a monster or stalker online ahead of the player. Goes through the
/// loop, so it is recorded, and refused during replays.
pub(crate) struct GameSpawnCommand;

impl CommandDeclaration for GameSpawnCommand {
  const NAME: &'static str = "spawn";
  const ABOUT: &'static str = "creates a monster or stalker of the entity, online and at full health, 4 m ahead of \
    the player. A stalker gets a specific character and its supplies. The command is recorded, so a replay refuses it";

  type Availability = Development;
  type Arguments = GameSpawnArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameSpawnCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameSpawnArguments) -> ConsoleReply {
    let done: String = format!("Spawned '{}'", arguments.entity);

    line.send(
      GameCommandKind::World(GameWorldCommand::Spawn(xrf_game_state::GameSpawnCommand {
        entity: EntityName::new(&arguments.entity),
      })),
      &done,
    )
  }
}
