use std::fmt;

use crate::console_argument::ConsoleArgument;
use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;

/// Command handler run against the family context `F::Context` with the text after the name. Closures let runtime and
/// script commands carry their state; they must name the context type in full, such as `|state: &mut
/// GameConsoleState<'_>, _|`, to work for every borrow. Answers now or later (`ConsoleReply`).
pub type ConsoleRun<F> =
  Box<dyn for<'a> Fn(&mut <F as ConsoleFamily>::Context<'a>, Option<&str>) -> ConsoleReply + Send>;

/// Console command: name, usage and help for `help` and suggestions, listed arguments, and handler.
pub struct ConsoleCommand<F: ConsoleFamily> {
  /// Name a line starts with.
  pub name: String,
  /// Usage after the name, such as `<x> <y> <z>`; empty when it takes nothing.
  pub usage: String,
  /// Help text for `help` and suggestions.
  pub help: String,
  /// Listed arguments by position after the name; free-form words such as numbers, ids and names have none.
  pub arguments: Vec<ConsoleArgument>,
  /// Handler.
  pub run: ConsoleRun<F>,
}

impl<F: ConsoleFamily> ConsoleCommand<F> {
  /// Creates command `name` with `usage`, `help` and handler `run`, which answers with a `ConsoleAnswer` or a later
  /// `ConsoleReply`. Add listed arguments with `with_argument`.
  pub fn new<R: Into<ConsoleReply>>(
    name: impl Into<String>,
    usage: impl Into<String>,
    help: impl Into<String>,
    run: impl for<'a> Fn(&mut F::Context<'a>, Option<&str>) -> R + Send + 'static,
  ) -> Self {
    Self {
      name: name.into(),
      usage: usage.into(),
      help: help.into(),
      arguments: Vec::new(),
      run: Box::new(move |context: &mut F::Context<'_>, argument: Option<&str>| run(context, argument).into()),
    }
  }

  /// Adds `argument` at the next position, for `help <command>` and completion.
  #[must_use]
  pub fn with_argument(mut self, argument: ConsoleArgument) -> Self {
    self.arguments.push(argument);

    self
  }
}

impl<F: ConsoleFamily> fmt::Debug for ConsoleCommand<F> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ConsoleCommand")
      .field("name", &self.name)
      .field("usage", &self.usage)
      .field("help", &self.help)
      .field("arguments", &self.arguments)
      .finish_non_exhaustive()
  }
}
