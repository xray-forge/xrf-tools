use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::run::timing::game_main_times::GameMainTimes;
use crate::tools::timing::commands::game_timings_commands::GameTimingsCommands;
use crate::tools::timing::game_main_times_text::GameMainTimesText;

/// `timings main`, a verb of the timings group: what the main thread's work cost over the last second, answered at
/// once from the record the game is assembled with (`GameMainTimes`), also during loading.
pub(crate) struct GameTimingsMainCommand;

impl CommandDeclaration for GameTimingsMainCommand {
  const NAME: &'static str = "main";
  const GROUP: Option<&'static str> = Some(GameTimingsCommands::TIMINGS);
  const ABOUT: &'static str = "what the main thread's work cost over the last second: each iteration with its wait \
    for events left out and its events, flow, console, layers' update and draw, then each build of the overlay with \
    its game side, egui run and tessellation, each its latest, mean and worst milliseconds, and how many iterations \
    and builds came a second";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameTimingsMainCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(
      state.with_extension(&Self::signature().format_name(), |times: &mut GameMainTimes| {
        ConsoleAnswer::succeed(GameMainTimesText::describe(times))
      }),
    )
  }
}
