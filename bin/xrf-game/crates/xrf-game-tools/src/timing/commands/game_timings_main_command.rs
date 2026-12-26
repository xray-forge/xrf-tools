use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_tools_family::GameToolsFamily;
use crate::console::game_tools_line::GameToolsLine;
use crate::timing::commands::game_timings_commands::GameTimingsCommands;
use crate::timing::game_main_times_text::GameMainTimesText;

/// `timings main`: cost of the main thread's work over the last second (`GameMainTimes`), also while loading.
pub(crate) struct GameTimingsMainCommand;

impl CommandDeclaration for GameTimingsMainCommand {
  const NAME: &'static str = "main";
  const GROUP: Option<&'static str> = Some(GameTimingsCommands::TIMINGS);
  const ABOUT: &'static str = "shows the cost of the main thread over the last second, as the latest, mean and worst \
    milliseconds. Covers each iteration, without its wait for events (events, flow, console, layer update and draw), \
    and each overlay build (game side, egui run, tessellation), with the count of both";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameToolsFamily> for GameTimingsMainCommand {
  fn run(line: &mut GameToolsLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(GameMainTimesText::describe(
      line.console.get_main_times(),
    )))
  }
}
