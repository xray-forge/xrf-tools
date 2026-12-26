use xrf_game_command::CommandValues;

use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;

/// Handler of a command, run with the family's context and values instead of a line's words.
pub type ConsoleValuesRun<F> =
  Box<dyn for<'a> Fn(&mut <F as ConsoleFamily>::Context<'a>, &CommandValues) -> ConsoleReply + Send>;
