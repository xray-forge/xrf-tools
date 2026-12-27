use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `knockdown`: the creature and the velocity its body is thrown at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameKnockdownArguments {
  /// Id of the online creature, as `find` shows it
  pub(crate) creature: u64,
  /// Speed in the direction the creature faces, in metres a second, negative for backwards; 0 by default
  #[argument(min = -20.0, max = 20.0)]
  pub(crate) forward: Option<f32>,
  /// Upward speed in metres a second, negative for downwards; 0 by default
  #[argument(min = -20.0, max = 20.0)]
  pub(crate) up: Option<f32>,
}

/// `knockdown <creature> [forward] [up]`: knocks a creature or the player down, as a blast does. Goes through the loop,
/// so it is recorded, and refused during replays.
pub(crate) struct GameKnockdownCommand;

impl CommandDeclaration for GameKnockdownCommand {
  const NAME: &'static str = "knockdown";
  const ABOUT: &'static str = "knocks an online creature down. Its body falls limp, thrown forward and up at the \
    given speeds, and a living creature gets up again";

  type Availability = Development;
  type Arguments = GameKnockdownArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameKnockdownCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameKnockdownArguments) -> ConsoleReply {
    let GameKnockdownArguments { creature, forward, up } = arguments;
    let (forward, up): (f32, f32) = (forward.unwrap_or(0.0), up.unwrap_or(0.0));

    line.send(
      GameCommandKind::World(GameWorldCommand::Knockdown(xrf_game_state::GameKnockdownCommand {
        creature,
        forward,
        up,
      })),
      &format!("Object {creature} is knocked down at {forward} m/s ahead and {up} m/s up"),
    )
  }
}
