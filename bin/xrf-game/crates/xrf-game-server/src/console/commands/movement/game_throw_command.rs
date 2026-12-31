use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_objects::EntityName;
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `throw`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameThrowArguments {
  /// Entity that flies, such as grenade_f1
  pub(crate) entity: String,
  /// Speed along the view in metres a second; 20 by default
  #[argument(min = 0.0, max = xrf_game_state::GameThrowCommand::MAX_SPEED)]
  pub(crate) speed: Option<f32>,
}

/// `throw <entity> [speed]`: throws a new projectile from the player's eye along the view. Goes through the loop, so it
/// is recorded, and refused during replays.
pub(crate) struct GameThrowCommand;

impl GameThrowCommand {
  /// Speed of a throw without one, in metres a second: a good throw by hand.
  const SPEED: f32 = 20.0;
}

impl CommandDeclaration for GameThrowCommand {
  const NAME: &'static str = "throw";
  const ABOUT: &'static str = "throws a new grenade, rocket or other projectile from the player's eye along the \
    view. It flies until its fuse ends it, and explodes if its entity does";

  type Availability = Development;
  type Arguments = GameThrowArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameThrowCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameThrowArguments) -> ConsoleReply {
    let GameThrowArguments { entity, speed } = arguments;
    let speed: f32 = speed.unwrap_or(Self::SPEED);
    let reply: String = format!("The player throws {entity} at {speed} m/s");

    line.send(
      GameCommandKind::World(GameWorldCommand::Throw(xrf_game_state::GameThrowCommand {
        entity: EntityName::new(&entity),
        speed,
      })),
      &reply,
    )
  }
}
