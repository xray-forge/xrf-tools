use std::fmt;
use std::sync::Arc;

use serde_json::Value;
use xrf_game_command::{CommandAnswer, CommandAnswering, CommandAvailability, CommandSignature, CommandValues};

use crate::console_answer::ConsoleAnswer;
use crate::console_argument::ConsoleArgument;
use crate::console_call::ConsoleCall;
use crate::console_command_info::ConsoleCommandInfo;
use crate::console_context::ConsoleContext;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;
use crate::console_wraps::ConsoleWraps;

/// Handler of a command, run with the family's context and a call of the command.
type ConsoleRun<F> =
  Box<dyn for<'a, 'c> Fn(&mut <F as ConsoleFamily>::Context<'a>, ConsoleCall<'c>) -> ConsoleReply + Send>;

/// Console command made from a declaration, with the handler that runs it.
pub struct ConsoleCommand<F: ConsoleFamily> {
  /// Whole name that starts a line, with the group before a verb (`time factor`).
  name: String,
  /// Declared signature, which the handler shares.
  signature: Arc<CommandSignature>,
  /// Listed arguments by position after the name; free-form words such as numbers, ids and names have none.
  arguments: Vec<ConsoleArgument>,
  /// Creates the typed answer's schema (`CommandAnswer::create_schema`); `None` for a command that answers only lines.
  answer: Option<fn() -> Value>,
  run: ConsoleRun<F>,
}

impl<F: ConsoleFamily> ConsoleCommand<F> {
  /// Formats the refusal of development command `name` outside a development run, which `help <command>` also shows
  /// there.
  pub(crate) fn describe_development(name: &str) -> String {
    format!("'{name}' is a development command; this run started without --development")
  }

  /// Creates the command `C` declares, as [`Self::of_signature`] does.
  pub fn of<C: ConsoleDeclaration<F> + 'static>() -> Self {
    Self::of_signature(C::signature(), Self::run_declared::<C>)
  }

  /// Creates the command of `signature`, with its name, usage, help and listed arguments, which `run` answers.
  ///
  /// A `Development` command is refused outside a development run (`ConsoleContext::is_development`) before its words
  /// or values are read. Supplied words must be in the context's list (`ConsoleContext::list_supplied`), in any case
  /// when typed and exactly when given as values. Errors use the command model's text.
  pub fn of_signature(
    signature: CommandSignature,
    run: impl for<'a> Fn(&mut F::Context<'a>, &CommandValues) -> ConsoleReply + Send + 'static,
  ) -> Self {
    let signature: Arc<CommandSignature> = Arc::new(signature);
    let declared: Arc<CommandSignature> = Arc::clone(&signature);

    Self {
      name: signature.format_name(),
      arguments: signature.arguments.iter().map(ConsoleArgument::from).collect(),
      signature,
      answer: None,
      run: Box::new(move |context: &mut F::Context<'_>, call: ConsoleCall<'_>| {
        if !Self::is_held_by(context, &declared) {
          return ConsoleReply::Now(ConsoleAnswer::fail(Self::describe_development(&declared.format_name())));
        }

        match call.read(&declared, |list: &str| Self::list_supplied(context, list)) {
          Ok(values) => run(context, &values),
          Err(error) => ConsoleReply::Now(ConsoleAnswer::fail(error.to_string())),
        }
      }),
    }
  }

  /// Creates the command `C` declares, as [`Self::of`] does, with the schema of its typed answer in
  /// [`Self::create_info`].
  pub fn answering<C: ConsoleDeclaration<F> + CommandAnswering + 'static>() -> Self {
    Self {
      answer: Some(<C::Answer as CommandAnswer>::create_schema),
      ..Self::of::<C>()
    }
  }

  /// Wraps the command for family `G`, whose context wraps this family's.
  ///
  /// It runs in the inner context, which also supplies its development gate and supplied lists.
  pub fn wrap<G: ConsoleWraps<F>>(self) -> ConsoleCommand<G> {
    let Self {
      name,
      signature,
      arguments,
      answer,
      run,
    } = self;

    ConsoleCommand {
      name,
      signature,
      arguments,
      answer,
      run: Box::new(move |context: &mut G::Context<'_>, call: ConsoleCall<'_>| run(G::get_inner(context), call)),
    }
  }

  /// Runs `call` against `context`.
  pub(crate) fn run(&self, context: &mut F::Context<'_>, call: ConsoleCall<'_>) -> ConsoleReply {
    (self.run)(context, call)
  }

  /// Returns the whole name that starts a line, with the group before a verb (`time factor`).
  pub fn get_name(&self) -> &str {
    &self.name
  }

  /// Returns its listed arguments by position after the name.
  pub(crate) fn get_arguments(&self) -> &[ConsoleArgument] {
    &self.arguments
  }

  /// Returns the declared signature, against which a call's values are read (`CommandValues::read_json`).
  pub fn get_signature(&self) -> &CommandSignature {
    &self.signature
  }

  /// Creates the command's description: its signature and the schema of its typed answer, if any.
  pub fn create_info(&self) -> ConsoleCommandInfo {
    ConsoleCommandInfo {
      signature: CommandSignature::clone(&self.signature),
      answer: self.answer.map(|create| create()),
    }
  }

  /// Returns the group, the first word of the name (`time` of `time factor`), or `None` for a lone command.
  pub fn get_group(&self) -> Option<&str> {
    self.name.split_once(' ').map(|(group, _)| group)
  }

  /// Returns the name within the group (`factor` of `time factor`), or the whole name of a lone command.
  pub fn get_verb(&self) -> &str {
    self.name.split_once(' ').map_or(self.name.as_str(), |(_, verb)| verb)
  }

  /// Replaces the listed argument of the same name with `argument`, or appends it at the next position.
  #[must_use]
  pub fn with_argument(mut self, argument: ConsoleArgument) -> Self {
    match self.arguments.iter_mut().find(|held| held.name == argument.name) {
      Some(held) => *held = argument,
      None => self.arguments.push(argument),
    }

    self
  }

  /// Returns whether the run of `context` holds the command: always for a `Release` command, else only in a development
  /// run.
  pub(crate) fn is_held(&self, context: &F::Context<'_>) -> bool {
    Self::is_held_by(context, &self.signature)
  }

  /// Returns whether the run of `context` holds the command of `signature`.
  fn is_held_by(context: &F::Context<'_>, signature: &CommandSignature) -> bool {
    match signature.availability {
      CommandAvailability::Release => true,
      CommandAvailability::Development => context.is_development(),
    }
  }

  /// Lists the value names of supplied list `list`, or `None` when `context` lists none now.
  fn list_supplied(context: &F::Context<'_>, list: &str) -> Option<Vec<String>> {
    context
      .list_supplied(list)
      .map(|values| values.into_iter().map(|value| value.name).collect())
  }

  /// Runs `C` with arguments read from `values`, or refuses values that its arguments type does not read.
  fn run_declared<C: ConsoleDeclaration<F>>(context: &mut F::Context<'_>, values: &CommandValues) -> ConsoleReply {
    match C::read_arguments(values) {
      Ok(arguments) => C::run(context, arguments),
      Err(error) => ConsoleReply::Now(ConsoleAnswer::fail(error.to_string())),
    }
  }
}

impl<F: ConsoleFamily> fmt::Debug for ConsoleCommand<F> {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    formatter
      .debug_struct("ConsoleCommand")
      .field("signature", &self.signature)
      .field("arguments", &self.arguments)
      .finish_non_exhaustive()
  }
}
