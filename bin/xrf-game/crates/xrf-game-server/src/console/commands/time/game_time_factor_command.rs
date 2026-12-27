use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommandKind, GameTimeCommand, GameWorldCommand};

use crate::console::commands::time::game_time_of_day_command::GameTimeOfDayCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::game_time_factor_read::GameTimeFactorRead;

/// Arguments of `time factor`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameTimeFactorArguments {
  /// Game seconds in a real second, above 0; shows the current value by default
  #[argument(above = 0.0)]
  pub factor: Option<f32>,
}

/// `time factor [factor]`, X-Ray's `al_time_factor`: shows the game seconds that pass in a second, or sets them. The
/// factor is above 0. A change goes through the loop, so it is recorded, and refused during replays.
pub struct GameTimeFactorCommand;

impl CommandDeclaration for GameTimeFactorCommand {
  const NAME: &'static str = "factor";
  const GROUP: Option<&'static str> = Some(GameTimeOfDayCommand::NAME);
  const ABOUT: &'static str = "shows or sets the number of game seconds in a real second, as X-Ray's al_time_factor";

  type Availability = Development;
  type Arguments = GameTimeFactorArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameTimeFactorCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: GameTimeFactorArguments) -> ConsoleReply {
    match arguments.factor {
      None => line.ask(GameTimeFactorRead),
      Some(factor) => line.send(
        GameCommandKind::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor })),
        &format!("{} = {factor}", Self::signature().format_name()),
      ),
    }
  }
}
