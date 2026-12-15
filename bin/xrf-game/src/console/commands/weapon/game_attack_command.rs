use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `attack` takes: the creature attacking, and its target or `off` to stop it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameAttackArguments {
  /// The attacking creature's id, as find shows it
  pub(crate) creature: u64,
  /// The target's id, as find shows it, or off to stop the attack; the player unless given
  #[argument(usage = "[target|off]")]
  pub(crate) target: Option<String>,
}

/// `attack <creature> [target|off]`: orders a creature to attack a target with the firearm in its hands, or stop,
/// through the loop, recorded and refused during replays.
pub(crate) struct GameAttackCommand;

impl GameAttackCommand {
  /// The word that ends an attack in place of a target.
  const OFF: &'static str = "off";

  /// Answer to an attack on the player, its target unnamed, while no game runs to have one.
  const NO_PLAYER: &'static str = "No game runs, so there is no player to attack";

  /// The loop's order for `arguments`, the target `player` when unnamed, or why the target does not read.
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
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameAttackArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameAttackCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameAttackArguments) -> ConsoleReply {
    match Self::create_order(&arguments, state.find_player()) {
      Ok(order) => {
        let done: String = match order.target {
          Some(target) => format!("Object {} attacks object {target}", order.attacker),
          None => format!("Object {} stops attacking", order.attacker),
        };

        state.send(GameCommand::World(GameWorldCommand::Attack(order)), &done)
      }
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }
}
