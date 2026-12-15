use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::timing::commands::game_timings_commands::GameTimingsCommands;
use crate::tools::timing::game_tick_times::GameTickTimes;

/// `timings tick`, a verb of the timings group: what the loop's ticks cost over the last second, read from what the
/// loop publishes without waiting on its thread.
pub(crate) struct GameTimingsTickCommand;

impl CommandDeclaration for GameTimingsTickCommand {
  const NAME: &'static str = "tick";
  const GROUP: Option<&'static str> = Some(GameTimingsCommands::TIMINGS);
  const ABOUT: &'static str = "what the game loop's ticks cost over the last second: the whole tick, the step, each \
    system in it and the frame's assembly, each its latest, mean and worst milliseconds, then how late ticks began and \
    how many began more than a tick late";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameTimingsTickCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(match state.get_loop() {
      Some(game_loop) => ConsoleAnswer::succeed(GameTickTimes::read(game_loop).describe()),
      None => ConsoleAnswer::fail(GameConsoleState::NO_GAME),
    })
  }
}
