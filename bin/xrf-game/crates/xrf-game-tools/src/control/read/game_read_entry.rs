use serde_json::Value;
use xrf_game_command::{CommandRefusal, CommandSignature, CommandValues};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// One declared read as the list of them holds it: what it is described by and what it runs.
pub(crate) struct GameReadEntry {
  pub(crate) signature: CommandSignature,
  run: fn(&mut GameReadLine<'_>, &CommandValues) -> Result<GameReadReply, CommandRefusal>,
}

impl GameReadEntry {
  /// The entry of read `R`, from its declaration.
  pub(crate) fn of<R: GameReadDeclaration>() -> Self {
    Self {
      signature: R::signature(),
      run: |line, values| Ok(R::run(line, R::read_arguments(values)?)),
    }
  }

  /// Runs it over `line` with `given`, its arguments by name, or answers why its signature refuses them, in the
  /// console's words.
  pub(crate) fn run(&self, line: &mut GameReadLine<'_>, given: &Value) -> GameReadReply {
    CommandValues::read_json(&self.signature, given)
      .and_then(|values| (self.run)(line, &values))
      .unwrap_or_else(|refusal| GameReadReply::Now(Err(refusal.to_string())))
  }
}
