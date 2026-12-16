use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_server::GameServerLine;

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::timing::commands::game_timings_commands::GameTimingsCommands;
use crate::timing::game_tick_times::GameTickTimes;

/// `timings tick`, a verb of the timings group: what the loop's ticks cost over the last second, read from what the
/// loop publishes without waiting on its thread.
pub(crate) struct GameTimingsTickCommand;

impl CommandDeclaration for GameTimingsTickCommand {
  const NAME: &'static str = "tick";
  const GROUP: Option<&'static str> = Some(GameTimingsCommands::TIMINGS);
  const ABOUT: &'static str = "what the game loop's ticks cost over the last second: the whole tick, the step, each \
    system in it and the frame's assembly, each its latest, mean and worst milliseconds, then how late ticks began and \
    how many began more than a tick late";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameTimingsTickCommand {
  fn run(line: &mut GameToolsLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(match line.console.server.get_loop() {
      Some(game_loop) => ConsoleAnswer::succeed(GameTickTimes::read(game_loop).describe()),
      None => ConsoleAnswer::fail(GameServerLine::NO_GAME),
    })
  }
}
