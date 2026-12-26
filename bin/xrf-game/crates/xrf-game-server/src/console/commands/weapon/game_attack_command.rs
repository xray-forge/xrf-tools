use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `attack`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameAttackArguments {
  /// The attacking creature's id, as find shows it
  pub(crate) creature: u64,
  /// The target's id, as find shows it, or off to stop the attack; the player unless given
  #[argument(usage = "[target|off]")]
  pub(crate) target: Option<String>,
}

/// `attack <creature> [target|off]`: orders a creature to attack a target with the firearm in its hands, or to stop.
/// Goes through the loop, so it is recorded, and refused during replays.
pub(crate) struct GameAttackCommand;

impl GameAttackCommand {
  /// Word that stops the attack in place of a target.
  const OFF: &'static str = "off";

  /// Answer to an attack with no target given while no game runs.
  const NO_PLAYER: &'static str = "No game runs, so there is no player to attack";

  /// Creates the loop's order of `arguments`; the target is `player` when unnamed. A target that does not read returns
  /// the reason.
  pub(crate) fn create_order(
    arguments: &GameAttackArguments,
    player: Option<u64>,
  ) -> Result<xrf_game_state::GameAttackCommand, String> {
    let target: Option<u64> = match arguments.target.as_deref() {
      Some(Self::OFF) => None,
      Some(word) => Some(
        word
          .parse::<u64>()
          .map_err(|_| format!("'{word}' is no target id: give the number find shows, or off"))?,
      ),
      None => Some(player.ok_or_else(|| String::from(Self::NO_PLAYER))?),
    };

    Ok(xrf_game_state::GameAttackCommand {
      attacker: arguments.creature,
      target,
    })
  }
}

impl CommandDeclaration for GameAttackCommand {
  const NAME: &'static str = "attack";
  const ABOUT: &'static str = "has a creature aim from its eye at a target's chest, the player unless an id is \
    given, and pull its trigger every half second with the firearm in its hands; off stops it";

  type Availability = Development;
  type Arguments = GameAttackArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameAttackCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameAttackArguments) -> ConsoleReply {
    match Self::create_order(&arguments, line.find_player()) {
      Ok(order) => {
        let done: String = match order.target {
          Some(target) => format!("Object {} attacks object {target}", order.attacker),
          None => format!("Object {} stops attacking", order.attacker),
        };

        line.send(GameCommand::World(GameWorldCommand::Attack(order)), &done)
      }
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }
}
