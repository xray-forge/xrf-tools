use std::fmt;

use serde_json::Value;
use xrf_game_command::{
  CommandAnswer, CommandAnswering, CommandAvailability, CommandExposure, CommandRefusal, CommandSignature,
  CommandValues,
};

use crate::console_answer::ConsoleAnswer;
use crate::console_argument::ConsoleArgument;
use crate::console_command_info::ConsoleCommandInfo;
use crate::console_context::ConsoleContext;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_reply::ConsoleReply;
use crate::console_values_run::ConsoleValuesRun;
use crate::console_wraps::ConsoleWraps;

/// Handler of a command run against the family context `F::Context` with the words after its name, read against its
/// signature before its declaration runs. Answers now or later (`ConsoleReply`).
pub type ConsoleRun<F> =
  Box<dyn for<'a> Fn(&mut <F as ConsoleFamily>::Context<'a>, Option<&str>) -> ConsoleReply + Send>;

/// Console command, made from its declaration: name, usage and help for `help` and suggestions, listed arguments,
/// availability, the remote call agents reach it by where it is exposed, the handlers running it from a line's words
/// and from values, and its account as declared (`create_info`). `wrap` runs it in a context wrapping its family's.
pub struct ConsoleCommand<F: ConsoleFamily> {
  /// Whole name a line starts with: a group's verb in two words after its group (`time factor`), else one.
  pub name: String,
  /// Usage after the name, such as `<x> <y> <z>`; empty when it takes nothing.
  pub usage: String,
  /// Help text for `help` and suggestions.
  pub help: String,
  /// Listed arguments by position after the name; free-form words such as numbers, ids and names have none.
  pub arguments: Vec<ConsoleArgument>,
  /// Which builds hold it, as its declaration states.
  pub availability: CommandAvailability,
  /// The remote call agents reach it by with values, as its declaration names it; none for a command not exposed.
  pub exposure: Option<CommandExposure>,
  /// Handler run from a line's words.
  pub run: ConsoleRun<F>,
  /// Handler run from values, no line between (`ConsoleRegistry::execute_values`).
  pub run_values: ConsoleValuesRun<F>,
  /// Its declaration's signature, which everything above is read from, for its account (`create_info`).
  signature: CommandSignature,
  /// Its typed answer's schema (`CommandAnswer::create_schema`); none for a command answering lines alone.
  answer: Option<fn() -> Value>,
}

impl<F: ConsoleFamily> ConsoleCommand<F> {
  /// Answers that command `name` is a development command the run does not hold, as a line or a call of it is answered
  /// in a run that is not a development one, and `help <command>` says of it there.
  pub(crate) fn describe_development(name: &str) -> String {
    format!("'{name}' is a development command; this run started without --development")
  }

  /// Creates the command `C` declares: its name, usage, help, availability and exposure from its signature, and every
  /// argument at its position with its listed values, none for one unlisted or listing none, for `help <command>` and
  /// completion. A `Development` command is refused in a run that is not a development one
  /// (`ConsoleContext::is_development`) before any word is read, so every caller, a line, a key, a menu or a remote
  /// call, is held alike. A line's words are read against its signature into its arguments before it runs, a word of a
  /// supplied list held to the values the context lists (`ConsoleContext::list_supplied`) in any case, and a refusal
  /// answered in the model's words; values run it the same way with no line, a supplied word held exactly.
  pub fn of<C: ConsoleDeclaration<F> + 'static>() -> Self {
    let signature: CommandSignature = C::signature();
    let arguments: Vec<ConsoleArgument> = signature.arguments.iter().map(ConsoleArgument::from).collect();
    let values_signature: CommandSignature = signature.clone();
    let declared: CommandSignature = signature.clone();

    Self {
      name: signature.format_name(),
      usage: signature.format_usage(),
      help: String::from(signature.about),
      arguments,
      availability: signature.availability,
      exposure: signature.exposure,
      signature: declared,
      answer: None,
      run: Box::new(move |context: &mut F::Context<'_>, words: Option<&str>| {
        if let Some(refusal) = Self::refuse_unheld(context, &signature) {
          return refusal;
        }

        let held: Result<CommandValues, CommandRefusal> =
          CommandValues::read_words(&signature, words.unwrap_or_default()).and_then(|values| {
            values.hold_supplied(&signature, &|list: &str| Self::list_supplied(context, list), true)
          });

        match held {
          Ok(values) => Self::run_declared::<C>(context, &values),
          Err(refusal) => ConsoleReply::Now(ConsoleAnswer::fail(refusal.to_string())),
        }
      }),
      run_values: Box::new(move |context: &mut F::Context<'_>, values: &CommandValues| {
        if let Some(refusal) = Self::refuse_unheld(context, &values_signature) {
          return refusal;
        }

        match values.clone().hold_supplied(
          &values_signature,
          &|list: &str| Self::list_supplied(context, list),
          false,
        ) {
          Ok(values) => Self::run_declared::<C>(context, &values),
          Err(refusal) => ConsoleReply::Now(ConsoleAnswer::fail(refusal.to_string())),
        }
      }),
    }
  }

  /// Creates the command `C` declares, as [`Self::of`] does, answering its typed answer (`CommandAnswering::Answer`)
  /// beside its lines, whose schema its account gives (`create_info`).
  pub fn answering<C: ConsoleDeclaration<F> + CommandAnswering + 'static>() -> Self {
    Self {
      answer: Some(<C::Answer as CommandAnswer>::create_schema),
      ..Self::of::<C>()
    }
  }

  /// Wraps it for family `G`, whose context wraps this family's (`ConsoleWraps`): it runs in the inner context, its gate
  /// and supplied lists read from there, and keeps everything else.
  pub fn wrap<G: ConsoleWraps<F>>(self) -> ConsoleCommand<G> {
    let Self {
      name,
      usage,
      help,
      arguments,
      availability,
      exposure,
      run,
      run_values,
      signature,
      answer,
    } = self;

    ConsoleCommand {
      name,
      usage,
      help,
      arguments,
      availability,
      exposure,
      run: Box::new(move |context: &mut G::Context<'_>, words: Option<&str>| run(G::get_inner(context), words)),
      run_values: Box::new(move |context: &mut G::Context<'_>, values: &CommandValues| {
        run_values(G::get_inner(context), values)
      }),
      signature,
      answer,
    }
  }

  /// Its declaration's signature, which a call's values are read against (`CommandValues::read_json`).
  pub fn get_signature(&self) -> &CommandSignature {
    &self.signature
  }

  /// Its account as declared: its signature and its typed answer's schema, where it declares one.
  pub fn create_info(&self) -> ConsoleCommandInfo {
    ConsoleCommandInfo {
      signature: self.signature.clone(),
      answer: self.answer.map(|create| create()),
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

  /// Adds `argument` for `help <command>` and completion: at the position of the declared argument of its name, whose
  /// values it gives with their hints (`draw`'s kinds with their titles), else at the next position.
  #[must_use]
  pub fn with_argument(mut self, argument: ConsoleArgument) -> Self {
    match self.arguments.iter_mut().find(|held| held.name == argument.name) {
      Some(held) => *held = argument,
      None => self.arguments.push(argument),
    }

    self
  }

  /// Whether the run `context` serves holds it: every run a `Release` command, a development one alone a `Development`
  /// command.
  pub(crate) fn is_held(&self, context: &F::Context<'_>) -> bool {
    Self::is_held_by(context, &self.signature)
  }

  /// Whether the run `context` serves holds the command `signature` declares.
  fn is_held_by(context: &F::Context<'_>, signature: &CommandSignature) -> bool {
    match signature.availability {
      CommandAvailability::Release => true,
      CommandAvailability::Development => context.is_development(),
    }
  }

  /// Refuses the command `signature` declares where the run `context` serves does not hold it; none where it does.
  fn refuse_unheld(context: &F::Context<'_>, signature: &CommandSignature) -> Option<ConsoleReply> {
    (!Self::is_held_by(context, signature)).then(|| {
      ConsoleReply::Now(ConsoleAnswer::fail(Self::describe_development(
        &signature.format_name(),
      )))
    })
  }

  /// The names of the values `context` lists for supplied list `list` now; none where it lists none.
  fn list_supplied(context: &F::Context<'_>, list: &str) -> Option<Vec<String>> {
    context
      .list_supplied(list)
      .map(|values| values.into_iter().map(|value| value.name).collect())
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
      .field("exposure", &self.exposure)
      .finish_non_exhaustive()
  }
}
