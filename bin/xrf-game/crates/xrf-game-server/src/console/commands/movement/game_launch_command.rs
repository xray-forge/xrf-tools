use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `launch`: the creature and the velocity it is thrown at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLaunchArguments {
  /// The online creature's id, as find shows it
  pub(crate) creature: u64,
  /// Metres a second upwards, down below 0
  #[argument(min = -50.0, max = 50.0)]
  pub(crate) up: f32,
  /// Metres a second the way it faces, back below 0; straight up unless given
  #[argument(min = -50.0, max = 50.0)]
  pub(crate) forward: Option<f32>,
}

/// `launch <creature> <up> [forward]`: throws a creature or the player off its feet, as a jump or a blast does. Goes
/// through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameLaunchCommand;

impl CommandDeclaration for GameLaunchCommand {
  const NAME: &'static str = "launch";
  const ABOUT: &'static str = "throws an online creature off its feet at a speed up and the way it faces; it falls by \
    the level's collision and walks on from where it lands";

  type Availability = Development;
  type Arguments = GameLaunchArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLaunchCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLaunchArguments) -> ConsoleReply {
    let GameLaunchArguments { creature, up, forward } = arguments;
    let forward: f32 = forward.unwrap_or(0.0);

    line.send(
      GameCommand::World(GameWorldCommand::Launch(xrf_game_state::GameLaunchCommand {
        creature,
        forward,
        up,
      })),
      &format!("Object {creature} is launched {up} m/s up and {forward} m/s ahead"),
    )
  }
}
