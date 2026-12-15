use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameTimeCommand, GameWorldCommand};
use xrf_game_wire::{CommandAvailability, CommandDeclaration};

use crate::console::commands::time::game_time_factor_arguments::GameTimeFactorArguments;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_time_factor_read::GameTimeFactorRead;

/// `al_time_factor [factor]`, by its X-Ray name: shows how many game seconds a second the day runs, or sets it through
/// the loop, recorded and refused during replays. A factor is above 0, as in X-Ray, held so as the `f32` it is.
pub(crate) struct GameTimeFactorCommand;

impl CommandDeclaration for GameTimeFactorCommand {
  const NAME: &'static str = "al_time_factor";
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
        &format!("{} = {factor}", Self::NAME),
      ),
    }
  }
}
