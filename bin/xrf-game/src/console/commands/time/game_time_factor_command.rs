use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameTimeCommand, GameWorldCommand};

use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_time_factor_read::GameTimeFactorRead;

/// What `time factor` takes: the factor to set, shown with none.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameTimeFactorArguments {
  /// Game seconds a second, above 0; shown with none
  #[argument(above = 0.0)]
  pub(crate) factor: Option<f32>,
}

/// `time factor [factor]`, a verb of the time group and X-Ray's `al_time_factor`: shows how many game seconds a second
/// the day runs, or sets it through the loop, recorded and refused during replays. A factor is above 0, as in X-Ray,
/// held so as the `f32` it is.
pub(crate) struct GameTimeFactorCommand;

impl CommandDeclaration for GameTimeFactorCommand {
  const NAME: &'static str = "factor";
  const GROUP: Option<&'static str> = Some(GameTimeOfDayCommand::NAME);
  const ABOUT: &'static str = "shows or sets how many game seconds a second the day runs, as X-Ray's al_time_factor";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameTimeFactorArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameTimeFactorCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameTimeFactorArguments) -> ConsoleReply {
    match arguments.factor {
      None => state.ask(GameTimeFactorRead),
      Some(factor) => state.send(
        GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor })),
        &format!("{} = {factor}", Self::signature().format_name()),
      ),
    }
  }
}
