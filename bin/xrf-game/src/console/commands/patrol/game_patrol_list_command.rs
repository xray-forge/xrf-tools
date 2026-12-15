use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::patrol::game_patrol_commands::GamePatrolCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::patrol::game_patrol_list_read::GamePatrolListRead;

/// What `patrol list` takes: how many patrols to list, nearest first.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GamePatrolListArguments {
  /// The patrols to list, nearest first; 50 unless given, 200 at most
  #[argument(min = 1, max = GamePatrolListRead::MAX_ROWS)]
  pub(crate) count: Option<usize>,
}

/// `patrol list [count]`, a verb of the patrol group: lists the spawn patrols of the actor's level, the nearest first,
/// with their points. A cheat's, as it names the patrols `patrol walk` takes.
pub(crate) struct GamePatrolListCommand;

impl CommandDeclaration for GamePatrolListCommand {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some(GamePatrolCommands::PATROL);
  const ABOUT: &'static str = "lists the spawn patrols of the actor's level, the nearest first, with their points: 50 \
    unless counted, 200 at most";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GamePatrolListArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GamePatrolListCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GamePatrolListArguments) -> ConsoleReply {
    state.ask(GamePatrolListRead {
      rows: arguments.count.unwrap_or(GamePatrolListRead::ROWS),
    })
  }
}
