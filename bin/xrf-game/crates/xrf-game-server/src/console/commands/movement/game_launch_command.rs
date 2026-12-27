use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `launch`: the creature and the velocity it is thrown at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLaunchArguments {
  /// Id of the online creature, as `find` shows it
  pub(crate) creature: u64,
  /// Upward speed in metres a second, negative for downwards
  #[argument(min = -50.0, max = 50.0)]
  pub(crate) up: f32,
  /// Speed in the direction the creature faces, in metres a second, negative for backwards; 0 by default
  #[argument(min = -50.0, max = 50.0)]
  pub(crate) forward: Option<f32>,
}

/// `launch <creature> <up> [forward]`: throws a creature or the player off its feet, as a jump or a blast does. Goes
/// through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameLaunchCommand;

impl CommandDeclaration for GameLaunchCommand {
  const NAME: &'static str = "launch";
  const ABOUT: &'static str = "throws an online creature off its feet at the given speeds. It falls by the level's \
    collision and walks on from where it lands";

  type Availability = Development;
  type Arguments = GameLaunchArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLaunchCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLaunchArguments) -> ConsoleReply {
    let GameLaunchArguments { creature, up, forward } = arguments;
    let forward: f32 = forward.unwrap_or(0.0);

    line.send(
      GameCommandKind::World(GameWorldCommand::Launch(xrf_game_state::GameLaunchCommand {
        creature,
        forward,
        up,
      })),
      &format!("Object {creature} is launched {up} m/s up and {forward} m/s ahead"),
    )
  }
}
