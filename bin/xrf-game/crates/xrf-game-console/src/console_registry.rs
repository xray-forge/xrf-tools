use xrf_collections::BTreeMap;
use xrf_game_command::{
  CommandArgumentError, CommandAvailability, CommandAvailabilityMarker, CommandDeclaration, CommandSignature,
  CommandValues,
};
use xrf_text::EditDistance;

use crate::console_answer::ConsoleAnswer;
use crate::console_argument::ConsoleArgument;
use crate::console_choice::ConsoleChoice;
use crate::console_command::ConsoleCommand;
use crate::console_command_info::ConsoleCommandInfo;
use crate::console_completion::ConsoleCompletion;
use crate::console_context::ConsoleContext;
use crate::console_family::ConsoleFamily;
use crate::console_help_arguments::ConsoleHelpArguments;
use crate::console_help_command::ConsoleHelpCommand;
use crate::console_line::ConsoleLine;
use crate::console_reply::ConsoleReply;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;
use crate::console_wraps::ConsoleWraps;

/// Console commands over contexts of family `F`, run by typed lines.
///
/// A line is a command with its arguments, a variable's name to show it, or a name and value to set it. Commands whose
/// names share a first word are verbs of one group (`time factor`), and a command named by that word alone is the
/// group's own (`time`). `help` is built in. The registry holds no context; each line borrows one.
pub struct ConsoleRegistry<F: ConsoleFamily> {
  /// Registered commands by whole name, so a group's verbs follow its own command.
  commands: BTreeMap<String, ConsoleCommand<F>>,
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

  /// Number of nearest names `help` offers for an unknown name.
  const NEAREST: usize = 3;

  /// Indent of a group's verb under its group in `help`.
  const VERB_INDENT: &'static str = "  ";

  /// Mark after a command's usage in `help` when the run does not hold the command.
  const DEVELOPMENT_MARK: &'static str = " (development)";

  /// Adds `command`, returning the command it overrides. An override, also of `help`, is logged.
  pub fn register(&mut self, command: ConsoleCommand<F>) -> Option<ConsoleCommand<F>> {
    let name: String = command.name.clone();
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
      Some((command, _)) => Some(command.availability),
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
      Some((command, Some(words))) if self.is_group(&command.name) => {
        self.suggest_verb(&command.name, words, (command.run)(context, Some(words)))
      }
      Some((command, words)) => (command.run)(context, words),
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
    let typed: &str = words.split_whitespace().next().unwrap_or_default();
    let nearest: Option<&str> = EditDistance::find_closest(typed, self.list_verbs(group).map(ConsoleCommand::get_verb));

    if answer.is_failed
      && let Some(verb) = nearest
      && let Some(line) = answer.lines.last_mut()
    {
      *line = format!("{line}; did you mean '{group} {verb}'?");
    }

    ConsoleReply::Now(answer)
  }

  /// Runs the command with whole name `name` (`time factor`), or the built-in `help`, with `values` instead of a line.
  ///
  /// An unknown name is refused.
  pub fn execute_values(&self, context: &mut F::Context<'_>, name: &str, values: &CommandValues) -> ConsoleReply {
    match self.commands.get(name) {
      Some(command) => (command.run_values)(context, values),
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

  /// Reads the words after `help` into its arguments.
  ///
  /// # Errors
  ///
  /// Refuses words past its bounds.
  fn read_help(words: &str) -> Result<ConsoleHelpArguments, CommandArgumentError> {
    ConsoleHelpCommand::read_arguments(&CommandValues::read_words(&ConsoleHelpCommand::signature(), words)?)
  }

  /// Answers `help`: every command, or the description of the given name.
  fn help(&self, context: &F::Context<'_>, arguments: ConsoleHelpArguments) -> ConsoleAnswer {
    match arguments.name {
      Some(asked) => self.describe_name(context, &asked),
      None => ConsoleAnswer::succeed(self.describe(context)),
    }
  }

  /// Refuses `words` after `group`, whose first word is none of its verbs, and lists the verbs.
  fn refuse_verb(&self, group: &str, words: &str) -> ConsoleAnswer {
    let verb: &str = words.split_whitespace().next().unwrap_or_default();
    let verbs: Vec<&str> = self.list_verbs(group).map(ConsoleCommand::get_verb).collect();

    ConsoleAnswer::fail(format!(
      "'{verb}' is no command of {group}; it has {}",
      verbs.join(", ")
    ))
  }

  /// Completes a typed line as Tab does, or leaves it unchanged when nothing fits.
  ///
  /// The first word completes from command, group and variable names, one dotted segment at a time, with a space once
  /// unique. Later words complete from a group's verbs and the command's argument values, or from names for `help`.
  pub fn complete(&self, context: &F::Context<'_>, line: &str) -> ConsoleCompletion {
    let start: usize = line.len() - line.trim_start().len();

    match line[start..].find(char::is_whitespace) {
      None => self.complete_name(context, line, start),
      Some(end) => self.complete_argument(context, line, &line[start..start + end]),
    }
  }

  /// Completes the name from `start` to the end of `line` from all commands, groups and variables.
  fn complete_name(&self, context: &F::Context<'_>, line: &str, start: usize) -> ConsoleCompletion {
    let (before, typed): (&str, &str) = line.split_at(start);

    if typed.is_empty() {
      return Self::leave(line);
    }

    let variables: Vec<ConsoleVariable> = context.list_variables();
    let mut names: Vec<&str> = self
      .list_builtins()
      .chain(self.list_names())
      .chain(variables.iter().map(|variable| variable.name.as_str()))
      .filter(|name| name.starts_with(typed))
      .collect();

    names.sort_unstable();
    let Some(first) = names.first() else {
      return Self::leave(line);
    };
    let shared: usize = Self::measure_shared(&names);

    // Cut each name at its next dot after the shared part: the group it opens, or the whole name.
    let mut grouped: Vec<&str> = names
      .iter()
      .map(|name| match name[shared..].find('.') {
        Some(dot) => &name[..=shared + dot],
        None => name,
      })
      .collect();

    grouped.sort_unstable();
    grouped.dedup();

    let choices: Vec<ConsoleChoice> = grouped
      .iter()
      .map(|name| ConsoleChoice {
        name: String::from(*name),
        hint: self.describe_choice(name, &names, &variables),
        line: if name.ends_with('.') {
          format!("{before}{name}")
        } else {
          format!("{before}{name} ")
        },
      })
      .collect();
    let line: String = if names.len() == 1 {
      format!("{before}{first} ")
    } else {
      format!("{before}{}", &first[..shared])
    };

    ConsoleCompletion { line, choices }
  }

  /// Completes the last word of a line that starts with `name`: a group's verb, an argument value, or a name for
  /// `help`.
  fn complete_argument(&self, context: &F::Context<'_>, line: &str, name: &str) -> ConsoleCompletion {
    let typed: usize = line
      .chars()
      .rev()
      .take_while(|character| !character.is_whitespace())
      .map(char::len_utf8)
      .sum();
    let start: usize = line.len() - typed;
    let (before, word): (&str, &str) = line.split_at(start);
    let given: Vec<&str> = before.split_whitespace().collect();

    if name == Self::HELP && !self.commands.contains_key(Self::HELP) {
      return match given.as_slice() {
        [_] => self.complete_name(context, line, start),
        [_, group] if self.is_group(group) => Self::offer(line, word, &self.list_verb_values(group)),
        _ => Self::leave(line),
      };
    }

    let mut offered: Vec<ConsoleValue> = Vec::new();

    if given.len() == 1 {
      offered.extend(self.list_verb_values(name));
    }

    let verb: Option<String> = given.get(1).map(|verb| format!("{name} {verb}"));
    let (whole, words): (&str, &[&str]) = match verb.as_deref() {
      Some(whole) if self.commands.contains_key(whole) => (whole, &given[2..]),
      _ => (name, &given[1..]),
    };

    if let Some(command) = self.commands.get(whole) {
      let find_named = |word: &str| {
        let (name, _) = word.split_once('=')?;

        command.arguments.iter().find(|argument| argument.name == name)
      };

      if let (Some(argument), Some((_, value))) = (find_named(word), word.split_once('=')) {
        return Self::offer(line, value, &argument.list_values(context));
      }

      let is_given = |argument: &ConsoleArgument| {
        words
          .iter()
          .filter_map(|word| find_named(word))
          .any(|given| given.name == argument.name)
      };
      let place: usize = words.iter().filter(|word| find_named(word).is_none()).count();
      let placed: Option<&ConsoleArgument> = command
        .arguments
        .iter()
        .filter(|argument| !argument.is_named)
        .nth(place);

      if let Some(argument) = placed {
        offered.extend(argument.list_values(context));
      }

      offered.extend(
        command
          .arguments
          .iter()
          .filter(|argument| argument.is_named && !is_given(argument))
          .map(|argument| ConsoleValue {
            name: format!("{}=", argument.name),
            hint: String::new(),
          }),
      );
    }

    Self::offer(line, word, &offered)
  }

  /// Completes `word`, the end of `line`, from the `offered` values that start with it, ignoring ASCII case.
  fn offer(line: &str, word: &str, offered: &[ConsoleValue]) -> ConsoleCompletion {
    let before: &str = &line[..line.len() - word.len()];
    // The value of an argument given by name follows its `=`.
    let end = |name: &str| if name.ends_with('=') { "" } else { " " };
    let lowered: String = word.to_ascii_lowercase();
    let values: Vec<&ConsoleValue> = offered
      .iter()
      .filter(|value| value.name.to_ascii_lowercase().starts_with(&lowered))
      .collect();
    let names: Vec<&str> = values.iter().map(|value| value.name.as_str()).collect();
    let Some(first) = names.first() else {
      return Self::leave(line);
    };
    let completed: String = if names.len() == 1 {
      format!("{before}{first}{}", end(first))
    } else {
      format!("{before}{}", &first[..Self::measure_shared(&names).max(word.len())])
    };

    ConsoleCompletion {
      line: completed,
      choices: values
        .iter()
        .map(|value| ConsoleChoice {
          name: value.name.clone(),
          hint: value.hint.clone(),
          line: format!("{before}{}{}", value.name, end(&value.name)),
        })
        .collect(),
    }
  }

  /// Returns `line` unchanged with no choices.
  fn leave(line: &str) -> ConsoleCompletion {
    ConsoleCompletion {
      line: line.to_owned(),
      choices: Vec::new(),
    }
  }

  /// Returns the byte length of the common prefix of `names`, ignoring ASCII case, cut on a character boundary; zero
  /// for no names.
  fn measure_shared(names: &[&str]) -> usize {
    let Some(first) = names.first() else {
      return 0;
    };
    let mut shared: usize = names.iter().fold(first.len(), |shared, name| {
      first
        .bytes()
        .zip(name.bytes())
        .take(shared)
        .take_while(|(left, right)| left.eq_ignore_ascii_case(right))
        .count()
    });

    // The shared length is counted in bytes, so it may end inside a character.
    while !first.is_char_boundary(shared) {
      shared -= 1;
    }

    shared
  }

  /// Returns the hint of choice `name`: a variable group's size, a variable's value, or a command's usage and help.
  fn describe_choice(&self, name: &str, names: &[&str], variables: &[ConsoleVariable]) -> String {
    if name.ends_with('.') {
      let count: usize = names.iter().filter(|other| other.starts_with(name)).count();

      return format!("{count} {}", if count == 1 { "variable" } else { "variables" });
    }

    if let Some(variable) = variables.iter().find(|variable| variable.name == name) {
      return format!("= {}", variable.value);
    }

    match self.commands.get(name) {
      Some(command) => Self::describe_usage(command),
      None if self.is_group(name) => self.describe_group_alone(name),
      None => ConsoleHelpCommand::signature()
        .format_help()
        .trim_start_matches(Self::HELP)
        .trim_start()
        .to_owned(),
    }
  }

  /// Formats `command`'s usage and help text, as `help` writes them after its name.
  fn describe_usage(command: &ConsoleCommand<F>) -> String {
    if command.usage.is_empty() {
      command.help.clone()
    } else {
      format!("{} - {}", command.usage, command.help)
    }
  }

  /// Lists `help` unless a command overrides it.
  fn list_builtins(&self) -> impl Iterator<Item = &str> {
    [Self::HELP]
      .into_iter()
      .filter(|name| !self.commands.contains_key(*name))
  }

  /// Lists the names that start a line, in name order: each lone command and each group once.
  fn list_names(&self) -> impl Iterator<Item = &str> {
    let mut names: Vec<&str> = self
      .commands
      .values()
      .map(|command| command.get_group().unwrap_or(&command.name))
      .collect();

    // A group's own command and its verbs are adjacent, because their names share the first word.
    names.dedup();

    names.into_iter()
  }

  /// Returns whether `name` is a group with at least one verb.
  fn is_group(&self, name: &str) -> bool {
    self.list_verbs(name).next().is_some()
  }

  /// Lists group `group`'s verbs in name order.
  fn list_verbs<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a ConsoleCommand<F>> {
    self
      .commands
      .values()
      .filter(move |command| command.get_group() == Some(group))
  }

  /// Lists the verbs of `group` as completion values, each with its usage and help text.
  fn list_verb_values(&self, group: &str) -> Vec<ConsoleValue> {
    self
      .list_verbs(group)
      .map(|command| ConsoleValue::new(command.get_verb(), Self::describe_usage(command)))
      .collect()
  }

  /// Lists `help`'s lines: every command, each group once with its verbs under it, then the usage of variables.
  fn describe(&self, context: &F::Context<'_>) -> Vec<String> {
    let mut lines: Vec<String> = self
      .list_builtins()
      .map(|_| ConsoleHelpCommand::signature().format_help())
      .collect();

    for name in self.list_names() {
      match self.commands.get(name) {
        Some(command) if !self.is_group(name) => lines.push(Self::format_command(context, command)),
        _ => {
          lines.push(self.format_group(context, name));
          lines.extend(self.format_verbs(context, name));
        }
      }
    }

    lines.push(String::from("<variable> shows it, <variable> <value> sets it"));

    lines
  }

  /// Lists the lines of `help <group>`: the group's line, its own command's argument values, then its verbs.
  fn describe_group(&self, context: &F::Context<'_>, group: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.format_group(context, group)];

    if let Some(command) = self.commands.get(group) {
      lines.extend(Self::describe_arguments(context, command));
    }

    lines.extend(self.format_verbs(context, group));

    lines
  }

  /// Formats the line of `group` in `help`: its own command's, or the list of its verbs.
  fn format_group(&self, context: &F::Context<'_>, group: &str) -> String {
    match self.commands.get(group) {
      Some(command) => Self::format_command(context, command),
      None => format!("{group} - {}", self.describe_group_alone(group)),
    }
  }

  /// Describes a group without its own command, whose name lists its verbs.
  fn describe_group_alone(&self, group: &str) -> String {
    let verbs: Vec<&str> = self.list_verbs(group).map(ConsoleCommand::get_verb).collect();

    format!("lists its commands: {}", verbs.join(", "))
  }

  /// Formats the lines of `group`'s verbs in `help`, indented under the group.
  fn format_verbs<'a>(&'a self, context: &'a F::Context<'_>, group: &'a str) -> impl Iterator<Item = String> + 'a {
    self
      .list_verbs(group)
      .map(move |command| format!("{}{}", Self::VERB_INDENT, Self::format_command(context, command)))
  }

  /// Answers `help <asked>` for a group's verb, a group, a command, a variable or a group of variables.
  ///
  /// Refuses extra words, and an unknown name with the nearest names.
  fn describe_name(&self, context: &F::Context<'_>, asked: &str) -> ConsoleAnswer {
    let words: Vec<&str> = asked.split_whitespace().collect();
    let name: &str = words.first().copied().unwrap_or_default();

    if let [group, verb] = words.as_slice()
      && let Some(command) = self.commands.get(&format!("{group} {verb}"))
    {
      return ConsoleAnswer::succeed(Self::describe_command(context, command));
    }

    if let Some(extra) = words.get(1) {
      return if self.is_group(name) {
        self.refuse_verb(name, extra)
      } else {
        ConsoleAnswer::fail(format!("'{extra}' is past what help takes: one command or variable"))
      };
    }

    // A group may share its name with a group of variables (`view` beside `view.`), so describe both.
    if self.is_group(name) {
      let mut lines: Vec<String> = self.describe_group(context, name);

      lines.extend(context.describe_variable(name).unwrap_or_default());

      return ConsoleAnswer::succeed(lines);
    }

    if let Some(command) = self.commands.get(name) {
      return ConsoleAnswer::succeed(Self::describe_command(context, command));
    }

    if self.list_builtins().any(|builtin| builtin == name) {
      return ConsoleAnswer::succeed(vec![ConsoleHelpCommand::signature().format_help()]);
    }

    let variables: Vec<ConsoleVariable> = context.list_variables();

    if let Some(variable) = variables.iter().find(|variable| variable.name == name) {
      let mut lines: Vec<String> = vec![Self::format_variable(variable)];

      lines.extend(context.describe_variable(name).unwrap_or_default());

      return ConsoleAnswer::succeed(lines);
    }

    if let Some(lines) = context.describe_variable(name) {
      return ConsoleAnswer::succeed(lines);
    }

    ConsoleAnswer::fail(format!(
      "No command or variable is named '{name}'; the nearest are {}",
      self.find_nearest(name, &variables).join(", ")
    ))
  }

  /// Lists the lines of `help <command>`: its line, its argument values, and a refusal sentence when the run does not
  /// hold it.
  fn describe_command(context: &F::Context<'_>, command: &ConsoleCommand<F>) -> Vec<String> {
    let mut lines: Vec<String> = vec![Self::format_command(context, command)];

    lines.extend(Self::describe_arguments(context, command));

    if !command.is_held(context) {
      lines.push(ConsoleCommand::<F>::describe_development(&command.name));
    }

    lines
  }

  /// Formats the lines of `command`'s listed arguments, with supplied lists as `context` lists them now.
  fn describe_arguments<'a>(
    context: &'a F::Context<'_>,
    command: &'a ConsoleCommand<F>,
  ) -> impl Iterator<Item = String> + 'a {
    command
      .arguments
      .iter()
      .filter_map(move |argument| argument.describe(context))
  }

  /// Finds the command, group and variable names nearest `name` by edit distance, nearest first, ties by name.
  fn find_nearest<'a>(&'a self, name: &str, variables: &'a [ConsoleVariable]) -> Vec<&'a str> {
    let mut names: Vec<&str> = self
      .list_builtins()
      .chain(self.list_names())
      .chain(variables.iter().map(|variable| variable.name.as_str()))
      .collect();

    names.sort_unstable_by(|left, right| {
      EditDistance::measure(name, left)
        .cmp(&EditDistance::measure(name, right))
        .then_with(|| left.cmp(right))
    });
    names.truncate(Self::NEAREST);

    names
  }

  /// Formats `command`'s line in `help`: name, usage, the development mark when the run does not hold it, and help
  /// text.
  fn format_command(context: &F::Context<'_>, command: &ConsoleCommand<F>) -> String {
    let mark: &str = if command.is_held(context) {
      ""
    } else {
      Self::DEVELOPMENT_MARK
    };

    if command.usage.is_empty() {
      format!("{}{mark} - {}", command.name, command.help)
    } else {
      format!("{} {}{mark} - {}", command.name, command.usage, command.help)
    }
  }

  /// Formats `variable` as `name = value`.
  fn format_variable(variable: &ConsoleVariable) -> String {
    format!("{} = {}", variable.name, variable.value)
  }
}
