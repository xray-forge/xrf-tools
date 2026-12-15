use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameTimeCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_time_of_day_read::GameTimeOfDayRead;

/// What `time` takes: the time of day to move forward to, shown with none.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTimeOfDayArguments {
  /// The time of day to move forward to, hh:mm; shown with none
  #[argument(usage = "[hh:mm]")]
  pub(crate) time: Option<String>,
}

/// `time [hh:mm]`, the time group's own command: shows the time of day, or moves game time forward to the next `hh:mm`
/// through the loop, never back, recorded and refused during replays.
pub(crate) struct GameTimeOfDayCommand;

impl GameTimeOfDayCommand {
  /// Parses `hh:mm` from `text` as milliseconds since midnight.
  pub(crate) fn read_time_of_day(text: &str) -> Option<u32> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let hours: u32 = hours.parse().ok().filter(|hours| *hours < 24)?;
    let minutes: u32 = minutes.parse().ok().filter(|minutes| *minutes < 60)?;

    Some((hours * 60 + minutes) * 60 * 1000)
  }
}

impl CommandDeclaration for GameTimeOfDayCommand {
  const NAME: &'static str = "time";
  const ABOUT: &'static str = "shows the time of day, or moves the game's time forward to the next hh:mm, never back";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameTimeOfDayArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameTimeOfDayCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameTimeOfDayArguments) -> ConsoleReply {
    let Some(time) = arguments.time else {
      return state.ask(GameTimeOfDayRead);
    };
    let Some(time_of_day) = Self::read_time_of_day(&time) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{time}' is no time of day: give hh:mm, as 22:00"
      )));
    };

    state.send(
      GameCommand::World(GameWorldCommand::Time(GameTimeCommand::AdvanceTo { time_of_day })),
      &format!("Game time moves forward to {time}"),
    )
  }
}
