use std::fmt;

use xrf_game_wire::{CommandAvailability, CommandSignature, CommandValues};

use crate::console_answer::ConsoleAnswer;
use crate::console_argument::ConsoleArgument;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;
use crate::console_values_run::ConsoleValuesRun;

/// Command handler run against the family context `F::Context` with the text after the name. Closures let runtime and
/// script commands carry their state; they must name the context type in full, such as `|state: &mut
/// GameConsoleState<'_>, _|`, to work for every borrow. Answers now or later (`ConsoleReply`).
pub type ConsoleRun<F> =
  Box<dyn for<'a> Fn(&mut <F as ConsoleFamily>::Context<'a>, Option<&str>) -> ConsoleReply + Send>;

/// Console command: name, usage and help for `help` and suggestions, listed arguments, availability, and handler.
pub struct ConsoleCommand<F: ConsoleFamily> {
  /// Whole name a line starts with: a group's verb in two words after its group (`time factor`), else one.
  pub name: String,
  /// Usage after the name, such as `<x> <y> <z>`; empty when it takes nothing.
  pub usage: String,
  /// Help text for `help` and suggestions.
  pub help: String,
  /// Listed arguments by position after the name; free-form words such as numbers, ids and names have none.
  pub arguments: Vec<ConsoleArgument>,
  /// Which builds hold it, as its declaration states; none for one made from a closure, which declares nothing.
  pub availability: Option<CommandAvailability>,
  /// Handler.
  pub run: ConsoleRun<F>,
  /// Handler run from values, for a command made from its declaration (`of`); none for one made from a closure over
  /// its text, which runs only from a line.
  pub run_values: Option<ConsoleValuesRun<F>>,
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
      availability: None,
      run: Box::new(move |context: &mut F::Context<'_>, argument: Option<&str>| run(context, argument).into()),
      run_values: None,
    }
  }

  /// Creates the command `C` declares: its name, usage, help and availability from its signature, and every argument
  /// at its position with its listed values, none for one unlisted or listing none, for `help <command>` and
  /// completion. A line's words are read against its signature
  /// into its arguments before it runs, a refusal answered in the model's words; values run it the same way with no
  /// line (`ConsoleRegistry::execute_values`).
  pub fn of<C: ConsoleDeclaration<F> + 'static>() -> Self {
    let signature: CommandSignature = C::signature();
    let arguments: Vec<ConsoleArgument> = signature.arguments.iter().map(ConsoleArgument::from).collect();

    Self {
      name: signature.format_name(),
      usage: signature.format_usage(),
      help: String::from(signature.about),
      arguments,
      availability: Some(signature.availability),
      run: Box::new(move |context: &mut F::Context<'_>, words: Option<&str>| {
        match CommandValues::read_words(&signature, words.unwrap_or_default()) {
          Ok(values) => Self::run_declared::<C>(context, &values),
          Err(refusal) => ConsoleReply::Now(ConsoleAnswer::fail(refusal.to_string())),
        }
      }),
      run_values: Some(Box::new(|context: &mut F::Context<'_>, values: &CommandValues| {
        Self::run_declared::<C>(context, values)
      })),
    }
  }

  /// The group it is a verb of, its name's first word (`time` of `time factor`); none for a lone command.
  pub fn get_group(&self) -> Option<&str> {
    self.name.split_once(' ').map(|(group, _)| group)
  }

  /// Its name within its group (`factor` of `time factor`), or its whole name where it is a lone command.
  pub fn get_verb(&self) -> &str {
    self.name.split_once(' ').map_or(self.name.as_str(), |(_, verb)| verb)
  }

  /// Adds `argument` for `help <command>` and completion: at the position of the declared argument of its name,
  /// whose values it gives (`bind`'s supplied actions), else at the next position.
  #[must_use]
  pub fn with_argument(mut self, argument: ConsoleArgument) -> Self {
    match self.arguments.iter_mut().find(|held| held.name == argument.name) {
      Some(held) => *held = argument,
      None => self.arguments.push(argument),
    }

    self
  }

  /// Runs `C` with `values` read into its arguments; values its arguments' type does not read are refused in the
  /// model's words.
  fn run_declared<C: ConsoleDeclaration<F>>(context: &mut F::Context<'_>, values: &CommandValues) -> ConsoleReply {
    match C::read_arguments(values) {
      Ok(arguments) => C::run(context, arguments),
      Err(refusal) => ConsoleReply::Now(ConsoleAnswer::fail(refusal.to_string())),
    }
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
      .field("availability", &self.availability)
      .field("is_declared", &self.run_values.is_some())
      .finish_non_exhaustive()
  }
}
