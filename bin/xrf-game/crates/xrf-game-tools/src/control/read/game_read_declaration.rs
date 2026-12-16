use xrf_game_command::{CommandDeclaration, Release};

use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// A read of the game the control endpoint answers: its declaration, as every caller sees it, and what it runs. It is
/// no console command. Every run answers it, since no gate stands before a read, so its availability is `Release`.
pub(crate) trait GameReadDeclaration: CommandDeclaration<Availability = Release> {
  /// Reads over `line` what `arguments`, ones within its declared bounds, ask for.
  fn run(line: &mut GameReadLine<'_>, arguments: Self::Arguments) -> GameReadReply;
}
