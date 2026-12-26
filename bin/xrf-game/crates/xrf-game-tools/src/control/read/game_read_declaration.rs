use xrf_game_command::{CommandDeclaration, Release};

use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;

/// Declaration of a read the control endpoint answers, with the code it runs.
///
/// A read is not a console command. Every run answers it, so its availability is `Release`.
pub(crate) trait GameReadDeclaration: CommandDeclaration<Availability = Release> {
  /// Runs the read over `line` with `arguments` within the declared bounds.
  fn run(line: &mut GameReadLine<'_>, arguments: Self::Arguments) -> GameReadReply;
}
