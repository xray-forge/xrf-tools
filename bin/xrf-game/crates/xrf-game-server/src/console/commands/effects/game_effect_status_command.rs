use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::effects::game_effect_commands::GameEffectCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::effects::game_effects_read::GameEffectsRead;

/// `effects status`: counts the effects on creatures, read between ticks. Development runs only.
pub(crate) struct GameEffectStatusCommand;

impl CommandDeclaration for GameEffectStatusCommand {
  const NAME: &'static str = "status";
  const GROUP: Option<&'static str> = Some(GameEffectCommands::EFFECTS);
  const ABOUT: &'static str = "counts the effects on creatures now, and the creatures under each";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameEffectStatusCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameEffectsRead)
  }
}
