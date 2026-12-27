use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_script::ScriptEventKind;
use xrf_game_state::{GameCommandKind, GameEmitEventCommand, GameWorldCommand};

use crate::console::commands::logic::game_logic_commands::GameLogicCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// Arguments of `logic emit_event`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameLogicEmitEventArguments {
  /// Event, as `when.event` names it
  #[argument(choice)]
  pub(crate) event: ScriptEventKind,
  /// Id of its subject, as `find` shows it; the player by default
  pub(crate) subject: Option<u64>,
  /// Id of the killer, attacker, item or volume that the event also names; nobody by default
  pub(crate) other: Option<u64>,
}

/// `logic emit_event <event> [subject] [other]`: emits an event for the world's logic. Goes through the loop, so it is
/// recorded, and refused during replays.
pub(crate) struct GameLogicEmitEventCommand;

impl CommandDeclaration for GameLogicEmitEventCommand {
  const NAME: &'static str = "emit_event";
  const GROUP: Option<&'static str> = Some(GameLogicCommands::LOGIC);
  const ABOUT: &'static str = "wakes the rules and state machines that wait for an event as if it had happened. Nothing \
    else changes: nobody dies of a death emitted, and no script hears it";

  type Availability = Development;
  type Arguments = GameLogicEmitEventArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameLogicEmitEventCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameLogicEmitEventArguments) -> ConsoleReply {
    let GameLogicEmitEventArguments { event, subject, other } = arguments;
    let Some(subject) = subject.or_else(|| line.find_player()) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_PLAYER));
    };
    let done: String = format!("Event '{}' is emitted for object {subject}", event.get_name());

    line.send(
      GameCommandKind::World(GameWorldCommand::EmitEvent(GameEmitEventCommand {
        event,
        subject,
        other,
      })),
      &done,
    )
  }
}
