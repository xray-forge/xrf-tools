use serde_json::Value;
use xrf_game_command::{CommandArgumentError, CommandSignature, CommandValues};

use crate::control::read::game_read_declaration::GameReadDeclaration;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Entry of a declared read in `GameReads`: its signature and the function that runs it.
pub(crate) struct GameReadEntry {
  pub(crate) signature: CommandSignature,
  run: fn(&mut GameReadLine<'_>, &CommandValues) -> Result<GameReadReply, CommandArgumentError>,
}

impl GameReadEntry {
  /// Creates the entry of read `R` from its declaration.
  pub(crate) fn of<R: GameReadDeclaration>() -> Self {
    Self {
      signature: R::signature(),
      run: |line, values| Ok(R::run(line, R::read_arguments(values)?)),
    }
  }

  /// Runs the read over `line` with arguments `given` by name, or answers with its signature's refusal.
  pub(crate) fn run(&self, line: &mut GameReadLine<'_>, given: &Value) -> GameReadReply {
    CommandValues::read_json(&self.signature, given)
      .and_then(|values| (self.run)(line, &values))
      .unwrap_or_else(|error| GameReadReply::Now(Err(error.to_string())))
  }
}
