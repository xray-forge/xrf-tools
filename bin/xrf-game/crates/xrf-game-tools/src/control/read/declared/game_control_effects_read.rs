use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_server::GameEffectsRead;

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// `effects`: counts of the effects on creatures, as `effects status` shows them.
pub(crate) struct GameControlEffectsRead;

impl CommandDeclaration for GameControlEffectsRead {
  const NAME: &'static str = "effects";
  const ABOUT: &'static str = "counts of the lasting effects on creatures now, and of the creatures under each. \
    `object` lists those on one creature";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl GameReadDeclaration for GameControlEffectsRead {
  fn run(line: &mut GameReadLine<'_>, _: CommandNoArguments) -> GameReadReply {
    line.ask(GameEffectsRead, |report| GameReadReply::encode(&report))
  }
}
