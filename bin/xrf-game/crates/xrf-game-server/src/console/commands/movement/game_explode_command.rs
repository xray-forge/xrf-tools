use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::EntityName;
use xrf_game_state::{GameCommandKind, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `explode`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameExplodeArguments {
  /// Entity that explodes, such as grenade_f1
  pub(crate) entity: String,
  /// X of the place, in metres in engine space
  pub(crate) x: f32,
  /// Y of the place, upwards, in metres in engine space
  pub(crate) y: f32,
  /// Z of the place, in metres in engine space
  pub(crate) z: f32,
}

/// `explode <entity> <x> <y> <z>`: sets off the explosion of a grenade, barrel or gas tank. Goes through the loop, so
/// it is recorded, and refused during replays.
pub(crate) struct GameExplodeCommand;

impl CommandDeclaration for GameExplodeCommand {
  const NAME: &'static str = "explode";
  const ABOUT: &'static str = "sets off the explosion of an entity at a place, as if the player caused it. Its \
    blast hurts and throws the creatures in reach, and its fragments fly as bullets";

  type Availability = Development;
  type Arguments = GameExplodeArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameExplodeCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameExplodeArguments) -> ConsoleReply {
    let GameExplodeArguments { entity, x, y, z } = arguments;
    let position: Vec3 = Vec3::new(x, y, z);
    let reply: String = format!("{entity} explodes at {position}");

    line.send(
      GameCommandKind::World(GameWorldCommand::Explode(xrf_game_state::GameExplodeCommand {
        entity: EntityName::new(&entity),
        position,
      })),
      &reply,
    )
  }
}
