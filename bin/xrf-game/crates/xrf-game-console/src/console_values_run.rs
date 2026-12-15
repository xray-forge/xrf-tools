use xrf_game_command::CommandValues;

use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;

/// Handler of a declared command run against the family context `F::Context` with values, no line between: the
/// values read into its arguments, then its run.
pub type ConsoleValuesRun<F> =
  Box<dyn for<'a> Fn(&mut <F as ConsoleFamily>::Context<'a>, &CommandValues) -> ConsoleReply + Send>;
