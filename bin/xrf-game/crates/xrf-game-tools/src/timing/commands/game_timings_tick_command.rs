use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_server::GameServerLine;

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::timing::commands::game_timings_commands::GameTimingsCommands;
use crate::timing::game_tick_times::GameTickTimes;

/// `timings tick`: cost of the loop's ticks over the last second, as the loop publishes it.
pub(crate) struct GameTimingsTickCommand;

impl CommandDeclaration for GameTimingsTickCommand {
  const NAME: &'static str = "tick";
  const GROUP: Option<&'static str> = Some(GameTimingsCommands::TIMINGS);
  const ABOUT: &'static str = "shows the cost of the game loop's ticks over the last second, as the latest, mean and \
    worst milliseconds: the whole tick, the step, each system and the frame's assembly. Also shows how late the ticks \
    began, and how many began more than a tick late";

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
