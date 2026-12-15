use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};
use xrf_game_state::{GameCommand, GameTimeCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_time_factor_read::GameTimeFactorRead;
use crate::read::game_time_of_day_read::GameTimeOfDayRead;

/// Console commands for game time. Changes go through the loop, so they are recorded, replayed and refused during
/// replays; reads happen between ticks.
pub(crate) struct GameTimeCommands;

impl GameTimeCommands {
  /// Time factor command, by its X-Ray name.
  pub(crate) const TIME_FACTOR: &'static str = "al_time_factor";

  /// Time of day command.
  pub(crate) const GAME_TIME: &'static str = "game_time";

  /// Creates the line that sets the time factor to `factor` game seconds per second.
  pub(crate) fn create_factor_line(factor: f32) -> String {
    format!("{} {factor}", Self::TIME_FACTOR)
  }

  /// Creates the line that advances game time to `time`, written `hh:mm`.
  pub(crate) fn create_time_line(time: &str) -> String {
    format!("{} {time}", Self::GAME_TIME)
  }

  /// Registers time commands.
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

  /// Sends the factor in `text` to the loop; it must be above zero, as in X-Ray, and is checked before sending.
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
      GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor })),
      &format!("al_time_factor = {factor}"),
    )
  }

  /// Sends an advance to the time of day in `text` to the loop.
  fn advance(state: &GameConsoleState<'_>, text: &str) -> ConsoleReply {
    let Some(time_of_day) = Self::read_time_of_day(text) else {
      return ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "'{text}' is no time of day: give hh:mm, as 22:00"
      )));
    };

    state.send(
      GameCommand::World(GameWorldCommand::Time(GameTimeCommand::AdvanceTo { time_of_day })),
      &format!("Game time moves forward to {}", text.trim()),
    )
  }

  /// Parses `hh:mm` from `text` as milliseconds since midnight.
  pub(crate) fn read_time_of_day(text: &str) -> Option<u32> {
    let (hours, minutes) = text.trim().split_once(':')?;
    let hours: u32 = hours.parse().ok().filter(|hours| *hours < 24)?;
    let minutes: u32 = minutes.parse().ok().filter(|minutes| *minutes < 60)?;

    Some((hours * 60 + minutes) * 60 * 1000)
  }
}
