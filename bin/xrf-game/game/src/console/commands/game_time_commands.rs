use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_time_factor_read::GameTimeFactorRead;
use crate::read::game_time_of_day_read::GameTimeOfDayRead;
use crate::state::game_command::GameCommand;
use crate::time::game_time_command::GameTimeCommand;

/// The console's commands for the game's time, the game's state: each change a time command sent through the loop, so
/// it is recorded and replayed, and refused while a replay plays; each alone a read between two ticks.
pub(crate) struct GameTimeCommands;

impl GameTimeCommands {
  /// The time factor's command, X-Ray's name for it.
  pub(crate) const TIME_FACTOR: &'static str = "al_time_factor";

  /// The time of day's command.
  pub(crate) const GAME_TIME: &'static str = "game_time";

  /// The line that sets the time factor to `factor` game seconds a second.
  pub(crate) fn create_factor_line(factor: f32) -> String {
    format!("{} {factor}", Self::TIME_FACTOR)
  }

  /// The line that moves the game's time forward to `time`, written `hh:mm`.
  pub(crate) fn create_time_line(time: &str) -> String {
    format!("{} {time}", Self::GAME_TIME)
  }

  /// Puts the time's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::TIME_FACTOR,
      "[factor]",
      "shows or sets how many game seconds a second the day runs, as X-Ray's al_time_factor",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| match argument {
        None => state.ask(GameTimeFactorRead),
        Some(text) => Self::set_factor(state, text),
      },
    ));
    registry.register(ConsoleCommand::new(
      Self::GAME_TIME,
      "[hh:mm]",
      "shows the time of day, or moves the game's time forward to the next hh:mm, never back",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| match argument {
        None => state.ask(GameTimeOfDayRead),
        Some(text) => Self::advance(state, text),
      },
    ));
  }

  /// Sends the factor `text` names, one above zero as X-Ray takes, to the loop; the time refuses any other too, but a
  /// line is told before anything is sent.
  fn set_factor(state: &GameConsoleState<'_>, text: &str) -> ConsoleReply {
    let Some(factor) = text
      .trim()
      .parse::<f32>()
      .ok()
      .filter(|factor| factor.is_finite() && *factor > 0.0)
    else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{text}' is no factor: give game seconds a second above 0, as 6"
      )));
    };

    state.send(
      GameCommand::Time(GameTimeCommand::SetFactor { factor }),
      &format!("al_time_factor = {factor}"),
    )
  }

  /// Sends a move forward to the time of day `text` names to the loop.
  fn advance(state: &GameConsoleState<'_>, text: &str) -> ConsoleReply {
    let Some(time_of_day) = Self::read_time_of_day(text) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{text}' is no time of day: give hh:mm, as 22:00"
      )));
    };

    state.send(
      GameCommand::Time(GameTimeCommand::AdvanceTo { time_of_day }),
      &format!("Game time moves forward to {}", text.trim()),
    )
  }

  /// The time of day `text` writes as `hh:mm`, in milliseconds since midnight; none for anything else.
  pub(crate) fn read_time_of_day(text: &str) -> Option<u32> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let hours: u32 = hours.parse().ok().filter(|hours| *hours < 24)?;
    let minutes: u32 = minutes.parse().ok().filter(|minutes| *minutes < 60)?;

    Some((hours * 60 + minutes) * 60 * 1000)
  }
}
