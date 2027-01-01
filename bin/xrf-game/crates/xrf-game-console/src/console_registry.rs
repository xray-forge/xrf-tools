use xrf_collections::BTreeMap;
use xrf_game_command::{
  CommandAvailability, CommandAvailabilityMarker, CommandDeclaration, CommandSignature, CommandValues,
};
use xrf_text::EditDistance;

use crate::console_answer::ConsoleAnswer;
use crate::console_call::ConsoleCall;
use crate::console_command::ConsoleCommand;
use crate::console_command_info::ConsoleCommandInfo;
use crate::console_context::ConsoleContext;
use crate::console_family::ConsoleFamily;
use crate::console_help_command::ConsoleHelpCommand;
use crate::console_line::ConsoleLine;
use crate::console_reply::ConsoleReply;
use crate::console_variable::ConsoleVariable;
use crate::console_wraps::ConsoleWraps;

/// Console commands over contexts of family `F`, run by typed lines.
///
/// A line is a command with its arguments, a variable's name to show it, or a name and value to set it. Commands whose
/// names share a first word are verbs of one group (`time factor`), and a command named by that word alone is the
/// group's own (`time`). `help` is built in. The registry holds no context; each line borrows one.
pub struct ConsoleRegistry<F: ConsoleFamily> {
  /// Registered commands by whole name, so a group's verbs follow its own command.
  pub(crate) commands: BTreeMap<String, ConsoleCommand<F>>,
}

impl<F: ConsoleFamily> Default for ConsoleRegistry<F> {
  fn default() -> Self {
    Self {
      commands: BTreeMap::new(),
    }
  }
}

impl<F: ConsoleFamily> ConsoleRegistry<F> {
  /// Name of the built-in `help`.
  pub const HELP: &'static str = ConsoleHelpCommand::NAME;

  /// Number of variables suggested for an unknown name.
  const SUGGESTED: usize = 5;

  /// Adds `command`, returning the command it overrides. An override, also of `help`, is logged.
  pub fn register(&mut self, command: ConsoleCommand<F>) -> Option<ConsoleCommand<F>> {
    let name: String = String::from(command.get_name());
    let replaced: Option<ConsoleCommand<F>> = self.commands.insert(name.clone(), command);

    if replaced.is_some() {
      log::info!("Console command '{name}' replaces the one registered under its name before");
    } else if name == Self::HELP {
      log::info!("Console command '{name}' takes the place of the console's own");
    }

    replaced
  }

  /// Returns the registry with `command` added, as [`Self::register`] does.
  #[must_use]
  pub fn with(mut self, command: ConsoleCommand<F>) -> Self {
    self.register(command);

    self
  }

  /// Adds every command of `other` as [`Self::register`] does, so `other`'s commands win overrides.
  pub fn extend(&mut self, other: Self) {
    for command in other.commands.into_values() {
      self.register(command);
    }
  }

  /// Wraps every command for family `G`, as [`ConsoleCommand::wrap`] does.
  pub fn wrap<G: ConsoleWraps<F>>(self) -> ConsoleRegistry<G> {
    ConsoleRegistry {
      commands: self
        .commands
        .into_iter()
        .map(|(name, command)| (name, command.wrap()))
        .collect(),
    }
  }

  /// Lists the registered commands by whole name, with `help` only when a command overrides it.
  pub fn list_commands(&self) -> impl Iterator<Item = &ConsoleCommand<F>> {
    self.commands.values()
  }

  /// Lists the description of every command by whole name, including the built-in `help` unless overridden.
  pub fn list_infos(&self) -> Vec<ConsoleCommandInfo> {
    let mut infos: Vec<ConsoleCommandInfo> = self.commands.values().map(ConsoleCommand::create_info).collect();

    if !self.commands.contains_key(Self::HELP) {
      infos.push(ConsoleCommandInfo {
        signature: ConsoleHelpCommand::signature(),
        answer: None,
      });
    }

    infos.sort_by_cached_key(|info| info.signature.format_name());

    infos
  }

  /// Returns the signature of the command with whole name `name` (`camera pose`), including the built-in `help`.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    match self.commands.get(name) {
      Some(command) => Some(command.get_signature().clone()),
      None => (name == Self::HELP).then(ConsoleHelpCommand::signature),
    }
  }

  /// Returns the availability of the command that line `text` runs, including the built-in `help`.
  ///
  /// Returns `None` for a group without its own command, a variable or an unknown name.
  pub fn find_availability(&self, text: &str) -> Option<CommandAvailability> {
    let line: ConsoleLine<'_> = ConsoleLine::parse(text)?;

    match self.find_command(&line) {
      Some((command, _)) => Some(command.get_signature().availability),
      None if line.name == Self::HELP => Some(<ConsoleHelpCommand as CommandDeclaration>::Availability::AVAILABILITY),
      None => None,
    }
  }

  /// Runs `text` against `context`: a group's verb or a registered command first, then `help`, a group's list of verbs,
  /// then a variable.
  ///
  /// A blank line gives an empty answer, and an unknown name fails with suggested variables. Only commands may answer
  /// later.
  pub fn execute(&self, context: &mut F::Context<'_>, text: &str) -> ConsoleReply {
    let Some(line) = ConsoleLine::parse(text) else {
      return ConsoleReply::Now(ConsoleAnswer::default());
    };

    match self.find_command(&line) {
      Some((command, Some(words))) if self.is_group(command.get_name()) => self.suggest_verb(
        command.get_name(),
        words,
        command.run(context, ConsoleCall::Words(words)),
      ),
      Some((command, words)) => command.run(context, ConsoleCall::Words(words.unwrap_or_default())),
      None => ConsoleReply::Now(self.execute_builtin(context, line)),
    }
  }

  /// Adds the verb of `group` nearest the first of `words` to `reply`, the refusal of the group's own command
  /// (`time faktor 3`).
  ///
  /// Nothing is added when no verb is near, or when the reply comes later, since that is the game's answer and not a
  /// refusal of the words.
  fn suggest_verb(&self, group: &str, words: &str, reply: ConsoleReply) -> ConsoleReply {
    let ConsoleReply::Now(mut answer) = reply else {
      return reply;
    };

    if answer.is_failed
      && let Some(line) = answer.lines.last_mut()
    {
      line.push_str(&self.format_nearest_verb(group, words));
    }

    ConsoleReply::Now(answer)
  }

  /// Formats the verb of `group` nearest the first of `words` as a suggestion after a refusal; empty when none is near.
  fn format_nearest_verb(&self, group: &str, words: &str) -> String {
    let typed: &str = words.split_whitespace().next().unwrap_or_default();

    EditDistance::find_closest(typed, self.list_verbs(group).map(ConsoleCommand::get_verb))
      .map(|verb| format!("; did you mean '{group} {verb}'?"))
      .unwrap_or_default()
  }

  /// Runs the command with whole name `name` (`time factor`), or the built-in `help`, with `values` instead of a line.
  ///
  /// An unknown name is refused.
  pub fn execute_values(&self, context: &mut F::Context<'_>, name: &str, values: &CommandValues) -> ConsoleReply {
    match self.commands.get(name) {
      Some(command) => command.run(context, ConsoleCall::Values(values)),
      None if name == Self::HELP => ConsoleReply::Now(match ConsoleHelpCommand::read_arguments(values) {
        Ok(arguments) => self.help(context, arguments),
        Err(error) => ConsoleAnswer::fail(error.to_string()),
      }),
      None => ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "Unknown command '{name}'; `help` lists them"
      ))),
    }
  }

  /// Finds the command `line` runs and its words: a group's verb (`time factor 5`), else the command of the first word
  /// (`time 22:00`).
  fn find_command<'a>(&self, line: &ConsoleLine<'a>) -> Option<(&ConsoleCommand<F>, Option<&'a str>)> {
    if let Some(argument) = line.argument {
      let (verb, words): (&str, Option<&str>) = match argument.split_once(char::is_whitespace) {
        Some((verb, words)) => (verb, Some(words.trim_start())),
        None => (argument, None),
      };

      if let Some(command) = self.commands.get(&format!("{} {verb}", line.name)) {
        return Some((command, words));
      }
    }

    self.commands.get(line.name).map(|command| (command, line.argument))
  }

  /// Runs a line that names no registered command: `help`, a group without its own command, or a variable.
  fn execute_builtin(&self, context: &mut F::Context<'_>, line: ConsoleLine<'_>) -> ConsoleAnswer {
    if line.name == Self::HELP {
      return match Self::read_help(line.argument.unwrap_or_default()) {
        Ok(arguments) => self.help(context, arguments),
        Err(error) => ConsoleAnswer::fail(error.to_string()),
      };
    }

    if self.is_group(line.name) {
      return match line.argument {
        None => ConsoleAnswer::succeed(self.describe_group(context, line.name)),
        Some(argument) => self.refuse_verb(line.name, argument),
      };
    }

    let variables: Vec<ConsoleVariable> = context.list_variables();

    if let Some(variable) = variables.iter().find(|variable| variable.name == line.name) {
      return match line.argument {
        Some(value) => context.set_variable(line.name, value),
        None => ConsoleAnswer::succeed(vec![Self::format_variable(variable)]),
      };
    }

    let suggested: Vec<&str> = variables
      .iter()
      .filter(|variable| variable.name.contains(line.name))
      .take(Self::SUGGESTED)
      .map(|variable| variable.name.as_str())
      .collect();

    ConsoleAnswer::fail(if suggested.is_empty() {
      format!("Unknown command or variable '{}'; `help` lists them", line.name)
    } else {
      format!(
        "Unknown command or variable '{}'; did you mean {}?",
        line.name,
        suggested.join(", ")
      )
    })
  }

  /// Refuses `words` after `group`, whose first word is none of its verbs, and lists the verbs.
  pub(crate) fn refuse_verb(&self, group: &str, words: &str) -> ConsoleAnswer {
    let verb: &str = words.split_whitespace().next().unwrap_or_default();
    let verbs: Vec<&str> = self.list_verbs(group).map(ConsoleCommand::get_verb).collect();

    ConsoleAnswer::fail(format!(
      "'{verb}' is no command of {group}; it has {}{}",
      verbs.join(", "),
      self.format_nearest_verb(group, verb)
    ))
  }

  /// Lists `help` unless a command overrides it.
  pub(crate) fn list_builtins(&self) -> impl Iterator<Item = &str> {
    [Self::HELP]
      .into_iter()
      .filter(|name| !self.commands.contains_key(*name))
  }

  /// Lists the names that start a line, in name order: each lone command and each group once.
  pub(crate) fn list_names(&self) -> impl Iterator<Item = &str> {
    let mut names: Vec<&str> = self
      .commands
      .values()
      .map(|command| command.get_group().unwrap_or(command.get_name()))
      .collect();

    // A group's own command and its verbs are adjacent, because their names share the first word.
    names.dedup();

    names.into_iter()
  }

  /// Returns whether `name` is a group with at least one verb.
  pub(crate) fn is_group(&self, name: &str) -> bool {
    self.list_verbs(name).next().is_some()
  }

  /// Lists group `group`'s verbs in name order.
  pub(crate) fn list_verbs<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a ConsoleCommand<F>> {
    self
      .commands
      .values()
      .filter(move |command| command.get_group() == Some(group))
  }

  /// Formats `variable` as `name = value`.
  pub(crate) fn format_variable(variable: &ConsoleVariable) -> String {
    format!("{} = {}", variable.name, variable.value)
  }
}
