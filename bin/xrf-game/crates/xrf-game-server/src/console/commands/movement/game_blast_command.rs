use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::EntityName;
use xrf_game_state::{GameCommandKind, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `blast`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameBlastArguments {
  /// Entity that explodes, such as grenade_f1
  pub(crate) entity: String,
  /// X of the place, in metres in engine space
  pub(crate) x: f32,
  /// Y of the place, upwards, in metres in engine space
  pub(crate) y: f32,
  /// Z of the place, in metres in engine space
  pub(crate) z: f32,
}

/// `blast <entity> <x> <y> <z>`: sets off the blast of a grenade, barrel or gas tank. Goes through the loop, so it is
/// recorded, and refused during replays.
pub(crate) struct GameBlastCommand;

impl CommandDeclaration for GameBlastCommand {
  const NAME: &'static str = "blast";
  const ABOUT: &'static str = "sets off the explosion of an entity at a place, as if the player caused it. It hurts \
    and throws every creature in reach";

  type Availability = Development;
  type Arguments = GameBlastArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameBlastCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameBlastArguments) -> ConsoleReply {
    let GameBlastArguments { entity, x, y, z } = arguments;
    let position: Vec3 = Vec3::new(x, y, z);
    let reply: String = format!("{entity} explodes at {position}");

    line.send(
      GameCommandKind::World(GameWorldCommand::Blast(xrf_game_state::GameBlastCommand {
        entity: EntityName::new(&entity),
        position,
      })),
      &reply,
    )
  }
}
