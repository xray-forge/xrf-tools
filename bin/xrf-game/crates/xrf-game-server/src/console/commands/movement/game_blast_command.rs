use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// What `blast` takes: what explodes and where.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameBlastArguments {
  /// The exploding section, as grenade_f1
  pub(crate) section: String,
  /// Metres in engine space
  pub(crate) x: f32,
  /// Metres in engine space, up
  pub(crate) y: f32,
  /// Metres in engine space
  pub(crate) z: f32,
}

/// `blast <section> <x> <y> <z>`: sets off the blast a grenade, rocket or gas tank makes, through the loop, recorded
/// and refused during replays.
pub(crate) struct GameBlastCommand;

impl CommandDeclaration for GameBlastCommand {
  const NAME: &'static str = "blast";
  const ABOUT: &'static str = "sets off the blast wave an exploding section makes at a place, as the player's own: \
    it hurts and throws every creature it reaches";

  type Availability = Development;
  type Arguments = GameBlastArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameBlastCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameBlastArguments) -> ConsoleReply {
    let GameBlastArguments { section, x, y, z } = arguments;
    let position: Vec3 = Vec3::new(x, y, z);
    let reply: String = format!("{section} explodes at {position}");

    line.send(
      GameCommand::World(GameWorldCommand::Blast(xrf_game_state::GameBlastCommand {
        section,
        position,
      })),
      &reply,
    )
  }
}
