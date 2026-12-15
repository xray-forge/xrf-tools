use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::{CommandAvailability, CommandDeclaration};

use crate::console::commands::pace::game_pause_arguments::GamePauseArguments;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;

/// `pause [on|off]`: holds the game under the developer pause, drawing on, or runs it again, as Escape and Pause do.
/// A loop command: never recorded, taken during replays.
pub(crate) struct GamePauseCommand;

impl CommandDeclaration for GamePauseCommand {
  const NAME: &'static str = "pause";
  const ABOUT: &'static str = "pauses the game's ticks, drawing on, or runs them again; switches with none, as Escape \
    and Pause do, a step running stopped where it stands";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GamePauseArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GamePauseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GamePauseArguments) -> ConsoleReply {
    state.with_pace(|pace| pace.pause(arguments.switch.map(GameConsoleSwitch::of)))
  }
}
