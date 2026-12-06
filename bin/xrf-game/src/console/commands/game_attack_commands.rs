use std::str::SplitWhitespace;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;

/// Console command ordering a creature to attack with the firearm in its hands. Orders go through the loop, so they are
/// recorded, replayed and refused during replays.
pub(crate) struct GameAttackCommands;

impl GameAttackCommands {
  pub(crate) const ATTACK: &'static str = "attack";

  /// The word that ends an attack in place of a target.
  const OFF: &'static str = "off";

  /// Registers the attack command.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::ATTACK,
      "<creature> [target|off]",
      "has a creature aim from its eye at a target's chest, the player unless an id is given, and pull its trigger \
       every half second with the firearm in its hands; off stops it",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::run(state, argument.unwrap_or_default()),
    ));
  }

  /// Sends the order `line` reads to the loop, or says why it does not read.
  fn run(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    match Self::read_command(line, state.find_player()) {
      Ok(command) => {
        let done: String = match command.target {
          Some(target) => format!("Object {} attacks object {target}", command.attacker),
          None => format!("Object {} stops attacking", command.attacker),
        };

        state.send(GameCommand::Attack(command), &done)
      }
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }

  /// Parses `line` as `<creature> [target|off]`, the target `player` when unnamed.
  pub(crate) fn read_command(line: &str, player: Option<u64>) -> Result<GameAttackCommand, String> {
    let mut words: SplitWhitespace<'_> = line.split_whitespace();
    let attacker: u64 = Self::read_id(words.next().unwrap_or_default(), "creature")?;
    let target: Option<u64> = match words.next() {
      Some(Self::OFF) => None,
      Some(word) => Some(Self::read_id(word, "target")?),
      None => Some(player.ok_or_else(|| String::from("No game runs, so there is no player to attack"))?),
    };

    if let Some(word) = words.next() {
      return Err(format!(
        "'{word}' is more than attack takes: a creature id, then a target id or off"
      ));
    }

    Ok(GameAttackCommand { attacker, target })
  }

  /// Parses `word` as the object id of a `role`.
  fn read_id(word: &str, role: &str) -> Result<u64, String> {
    word
      .parse::<u64>()
      .map_err(|_| format!("'{word}' is no {role} id: give the number find shows"))
  }
}
