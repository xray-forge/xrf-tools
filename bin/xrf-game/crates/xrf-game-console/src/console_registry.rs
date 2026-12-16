use std::collections::BTreeMap;

use xrf_game_command::{
  CommandAvailability, CommandAvailabilityMarker, CommandDeclaration, CommandRefusal, CommandSignature, CommandValues,
};

use crate::console_answer::ConsoleAnswer;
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

/// Console commands over contexts of family `F`, run by typed lines as X-Ray's console runs them: a command and its
/// arguments, a variable name to show it, or a name and value to set it. A command named in two words is its group's
/// verb (`time factor`): the commands sharing a first word are a group, and the one named by that word alone, where
/// registered, is the group's own (`time`). `help` is built in (`ConsoleHelpCommand`). It holds no context; each line
/// runs against one borrowed for it. `register` is the hook point for systems and scripts; registering an existing
/// name, `help` included, overrides it. `wrap` runs its commands in a context wrapping its family's; `extend` adds
/// another registry's commands.
pub struct ConsoleRegistry<F: ConsoleFamily> {
  /// Registered commands by whole name, a group's verbs right after its own command.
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
  /// Lists commands and variable usage; with a name, describes it.
  pub const HELP: &'static str = ConsoleHelpCommand::NAME;

  /// Number of variables suggested for an unknown name.
  const SUGGESTED: usize = 5;

  /// Number of nearest names `help` offers for an unknown name.
  const NEAREST: usize = 3;

  /// Indent of a group's verb under its group in `help`.
  const VERB_INDENT: &'static str = "  ";

  /// Letters a verb has at most for a typo of it to reach one edit, not two.
  const SHORT_VERB: usize = 4;

  /// Mark after a command's usage in `help` where the run does not hold it, as Source marks a cheat with
  /// `sv_cheats` off; a development run's help shows none.
  const DEVELOPMENT_MARK: &'static str = " (development)";

  /// Adds `command`, returning any command it overrides. Overrides, including of `help`, are logged once.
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

  /// Adds every command of `other` as [`Self::register`] does, so `other`'s wins an override, logged once.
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

  /// Lists the registered commands by whole name, `help` only where a command overrides it.
  pub fn list_commands(&self) -> impl Iterator<Item = &ConsoleCommand<F>> {
    self.commands.values()
  }

  /// Every command a line runs, as declared, by whole name: each registered one's account (`create_info`), and the
  /// built-in `help`'s where no command takes its place.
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

  /// The signature of the command `name` runs by its whole name (`camera pose`), as `execute_values` finds it, which a
  /// call's values are read against: a registered command's, the built-in `help`'s; none for a name no command has.
  pub fn find_signature(&self, name: &str) -> Option<CommandSignature> {
    match self.commands.get(name) {
      Some(command) => Some(command.get_signature().clone()),
      None => (name == Self::HELP).then(ConsoleHelpCommand::signature),
    }
  }

  /// Which runs hold the command line `text` runs, as `execute` finds it: its command's own as declared, the
  /// built-in `help`'s; none for a group's name alone, a variable or no command.
  pub fn find_availability(&self, text: &str) -> Option<CommandAvailability> {
    let line: ConsoleLine<'_> = ConsoleLine::parse(text)?;

    match self.find_command(&line) {
      Some((command, _)) => Some(command.availability),
      None if line.name == Self::HELP => Some(<ConsoleHelpCommand as CommandDeclaration>::Availability::AVAILABILITY),
      None => None,
    }
  }

  /// Runs `text` against `context`: a group's verb or a registered command first, then `help`, a group's verbs, then a
  /// variable. Blank lines answer nothing; unknown names fail with suggested variables; a group's own command refusing
  /// words whose first is near a verb suggests it. Only commands may answer later.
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

  /// Suggests group `group`'s verb nearest the first of `words` after its own command's refusal `reply` of them,
  /// where it is near enough to be a mistyped verb read as the command's value (`time faktor 3`), as cargo and git
  /// suggest a command; a refusal of words far from every verb is left as it is. A reply at once alone: a later one is
  /// the game's answer, never a word's refusal.
  fn suggest_verb(&self, group: &str, words: &str, reply: ConsoleReply) -> ConsoleReply {
    let ConsoleReply::Now(mut answer) = reply else {
      return reply;
    };
    let typed: &str = words.split_whitespace().next().unwrap_or_default();
    let nearest: Option<&str> = self
      .list_verbs(group)
      .map(ConsoleCommand::get_verb)
      .map(|verb| (verb, Self::measure_distance(typed, verb)))
      .filter(|(verb, distance)| *distance <= Self::measure_typo_reach(verb))
      .min_by_key(|(_, distance)| *distance)
      .map(|(verb, _)| verb);

    if answer.is_failed
      && let Some(verb) = nearest
      && let Some(line) = answer.lines.last_mut()
    {
      *line = format!("{line}; did you mean '{group} {verb}'?");
    }

    ConsoleReply::Now(answer)
  }

  /// The edit distance a typo of `verb` reaches: one for a verb of four letters or fewer, else two.
  fn measure_typo_reach(verb: &str) -> usize {
    if verb.chars().count() <= Self::SHORT_VERB { 1 } else { 2 }
  }

  /// Runs registered command `name`, a group's verb by its whole name (`time factor`), with `values` against
  /// `context`, as an agent or a script calls it, no line between; the built-in `help` too. Refuses a name no command
  /// is registered by.
  pub fn execute_values(&self, context: &mut F::Context<'_>, name: &str, values: &CommandValues) -> ConsoleReply {
    match self.commands.get(name) {
      Some(command) => (command.run_values)(context, values),
      None if name == Self::HELP => ConsoleReply::Now(match ConsoleHelpCommand::read_arguments(values) {
        Ok(arguments) => self.help(context, arguments),
        Err(refusal) => ConsoleAnswer::fail(refusal.to_string()),
      }),
      None => ConsoleReply::Now(ConsoleAnswer::fail(format!(
        "Unknown command '{name}'; `help` lists them"
      ))),
    }
  }

  /// Finds the command `line` runs and the words it is given: its group's verb where its second word names one (`time
  /// factor 5`), else the command its name is (`time 22:00`).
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

  /// Runs a line naming no registered command: `help`, a group's name alone or a word that is none of its verbs, or a
  /// variable.
  fn execute_builtin(&self, context: &mut F::Context<'_>, line: ConsoleLine<'_>) -> ConsoleAnswer {
    if line.name == Self::HELP {
      return match Self::read_help(line.argument.unwrap_or_default()) {
        Ok(arguments) => self.help(context, arguments),
        Err(refusal) => ConsoleAnswer::fail(refusal.to_string()),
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

  /// Reads `help`'s words into its arguments, as its declaration takes them.
  ///
  /// # Errors
  ///
  /// Refuses words past its bounds.
  fn read_help(words: &str) -> Result<ConsoleHelpArguments, CommandRefusal> {
    ConsoleHelpCommand::read_arguments(&CommandValues::read_words(&ConsoleHelpCommand::signature(), words)?)
  }

  /// Answers `help` with `arguments`: every command, or what the name it is given takes.
  fn help(&self, context: &F::Context<'_>, arguments: ConsoleHelpArguments) -> ConsoleAnswer {
    match arguments.name {
      Some(asked) => self.describe_name(context, &asked),
      None => ConsoleAnswer::succeed(self.describe(context)),
    }
  }

  /// Refuses `words` after group `group`'s name, whose first word is none of its verbs, naming them.
  fn refuse_verb(&self, group: &str, words: &str) -> ConsoleAnswer {
    let verb: &str = words.split_whitespace().next().unwrap_or_default();
    let verbs: Vec<&str> = self.list_verbs(group).map(ConsoleCommand::get_verb).collect();

    ConsoleAnswer::fail(format!(
      "'{verb}' is no command of {group}; it has {}",
      verbs.join(", ")
    ))
  }

  /// Completes a typed line as Tab does. The first word completes from command, group and variable names to the
  /// longest common prefix, one dotted segment at a time, with a space once unique. Later words complete from a
  /// group's verbs, then from the command's argument values in list order, or names for `help`; otherwise the line is
  /// left unchanged.
  pub fn complete(&self, context: &F::Context<'_>, line: &str) -> ConsoleCompletion {
    let start: usize = line.len() - line.trim_start().len();

    match line[start..].find(char::is_whitespace) {
      None => self.complete_name(context, line, start),
      Some(end) => self.complete_argument(context, line, &line[start..start + end]),
    }
  }

  /// Completes the name from `start` to the end of `line` from all commands, groups and variables, keeping the
  /// prefix.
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

    // Each name to its next dot past what they share: the group it opens, or the name itself.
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

  /// Completes the last word after `name`, a line's first word: a group's verb, then an argument value at its place,
  /// or a name for `help`.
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
    let (whole, place): (&str, usize) = match verb.as_deref() {
      Some(whole) if self.commands.contains_key(whole) => (whole, given.len() - 2),
      _ => (name, given.len() - 1),
    };

    if let Some(argument) = self
      .commands
      .get(whole)
      .and_then(|command| command.arguments.get(place))
    {
      offered.extend(argument.list_values(context));
    }

    Self::offer(line, word, &offered)
  }

  /// Completes `word`, the end of `line`, from the values `offered` it starts, ignoring case.
  fn offer(line: &str, word: &str, offered: &[ConsoleValue]) -> ConsoleCompletion {
    let before: &str = &line[..line.len() - word.len()];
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
      format!("{before}{first} ")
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
          line: format!("{before}{} ", value.name),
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

  /// Returns the byte length of the common prefix of `names`, cut on a character boundary; zero for none.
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

    // The shared start is counted in bytes; a name of more than ASCII is cut on a whole character.
    while !first.is_char_boundary(shared) {
      shared -= 1;
    }

    shared
  }

  /// Returns the hint for choice `name`: a variable group's size, a variable's value, a group's or a command's usage
  /// and description.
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

  /// Returns `command`'s usage and description, as its line in `help` writes them after its name.
  fn describe_usage(command: &ConsoleCommand<F>) -> String {
    if command.usage.is_empty() {
      command.help.clone()
    } else {
      format!("{} - {}", command.usage, command.help)
    }
  }

  /// Lists the built-in `help` unless a command overrides it.
  fn list_builtins(&self) -> impl Iterator<Item = &str> {
    [Self::HELP]
      .into_iter()
      .filter(|name| !self.commands.contains_key(*name))
  }

  /// Lists the names a line starts with, in name order: each lone command's and each group's once.
  fn list_names(&self) -> impl Iterator<Item = &str> {
    let mut names: Vec<&str> = self
      .commands
      .values()
      .map(|command| command.get_group().unwrap_or(&command.name))
      .collect();

    // A group's own command and its verbs sit together in name order, as their names share its first word.
    names.dedup();

    names.into_iter()
  }

  /// Returns whether `name` is a group's: some command is its verb.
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

  /// Lists group `group`'s verbs as completion offers them, each with its usage and description.
  fn list_verb_values(&self, group: &str) -> Vec<ConsoleValue> {
    self
      .list_verbs(group)
      .map(|command| ConsoleValue::new(command.get_verb(), Self::describe_usage(command)))
      .collect()
  }

  /// Returns `help`'s lines: every command's usage and description, a group once with its verbs under it, then
  /// variable usage; each command the run `context` serves does not hold marked so.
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

  /// Returns group `group`'s lines, as `help <group>` and its name alone answer: its own command's line and argument
  /// lists, or what its name alone does, then each verb's line.
  fn describe_group(&self, context: &F::Context<'_>, group: &str) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.format_group(context, group)];

    if let Some(command) = self.commands.get(group) {
      lines.extend(Self::describe_arguments(context, command));
    }

    lines.extend(self.format_verbs(context, group));

    lines
  }

  /// Formats group `group`'s line in `help` in the run `context` serves: its own command's, or what its name alone
  /// does.
  fn format_group(&self, context: &F::Context<'_>, group: &str) -> String {
    match self.commands.get(group) {
      Some(command) => Self::format_command(context, command),
      None => format!("{group} - {}", self.describe_group_alone(group)),
    }
  }

  /// Describes what group `group`'s name alone does where no command is its own: it lists its verbs.
  fn describe_group_alone(&self, group: &str) -> String {
    let verbs: Vec<&str> = self.list_verbs(group).map(ConsoleCommand::get_verb).collect();

    format!("lists its commands: {}", verbs.join(", "))
  }

  /// Formats group `group`'s verbs' lines in `help` in the run `context` serves, each indented under the group.
  fn format_verbs<'a>(&'a self, context: &'a F::Context<'_>, group: &'a str) -> impl Iterator<Item = String> + 'a {
    self
      .list_verbs(group)
      .map(move |command| format!("{}{}", Self::VERB_INDENT, Self::format_command(context, command)))
  }

  /// Returns `help <asked>`'s lines: a group's verb's or a command's usage and argument lists, a group's lines, a
  /// variable's value and description, or what the context says of a group of variables. Refuses extra words and
  /// unknown names, offering the nearest names.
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

    // A group sharing its name with a group of variables (`view` beside `view.`) adds what the context says of them.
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

  /// Returns `command`'s lines in `help <command>`: its line, then its listed arguments' values, then, where the run
  /// `context` serves does not hold it, that it is a development command.
  fn describe_command(context: &F::Context<'_>, command: &ConsoleCommand<F>) -> Vec<String> {
    let mut lines: Vec<String> = vec![Self::format_command(context, command)];

    lines.extend(Self::describe_arguments(context, command));

    if !command.is_held(context) {
      lines.push(ConsoleCommand::<F>::describe_development(&command.name));
    }

    lines
  }

  /// Returns `command`'s listed arguments' lines in `help`, each with its values, a supplied list's as `context` lists
  /// them now.
  fn describe_arguments<'a>(
    context: &'a F::Context<'_>,
    command: &'a ConsoleCommand<F>,
  ) -> impl Iterator<Item = String> + 'a {
    command
      .arguments
      .iter()
      .filter_map(move |argument| argument.describe(context))
  }

  /// Returns the command and variable names nearest `name` by edit distance, nearest first, ties by name.
  fn find_nearest<'a>(&'a self, name: &str, variables: &'a [ConsoleVariable]) -> Vec<&'a str> {
    let mut names: Vec<&str> = self
      .list_builtins()
      .chain(self.list_names())
      .chain(variables.iter().map(|variable| variable.name.as_str()))
      .collect();

    names.sort_unstable_by(|left, right| {
      Self::measure_distance(name, left)
        .cmp(&Self::measure_distance(name, right))
        .then_with(|| left.cmp(right))
    });
    names.truncate(Self::NEAREST);

    names
  }

  /// Returns the optimal string alignment distance between `left` and `right`: the edits Levenshtein counts, with two
  /// neighbouring characters swapped counted as one (Damerau's), as git counts the commands it suggests, so `giev` is
  /// one edit from `give`.
  fn measure_distance(left: &str, right: &str) -> usize {
    let left: Vec<char> = left.chars().collect();
    let right: Vec<char> = right.chars().collect();
    // The rows of the left word's characters two back, for a swap, and one back, then the row being filled.
    let mut before: Vec<usize> = vec![0; right.len() + 1];
    let mut last: Vec<usize> = (0..=right.len()).collect();
    let mut row: Vec<usize> = vec![0; right.len() + 1];

    for (index, left_character) in left.iter().enumerate() {
      row[0] = index + 1;

      for (column, right_character) in right.iter().enumerate() {
        let replaced: usize = last[column] + usize::from(left_character != right_character);
        let edited: usize = replaced.min(last[column + 1] + 1).min(row[column] + 1);
        let is_swapped: bool =
          index > 0 && column > 0 && *left_character == right[column - 1] && left[index - 1] == *right_character;

        row[column + 1] = if is_swapped {
          edited.min(before[column - 1] + 1)
        } else {
          edited
        };
      }

      std::mem::swap(&mut before, &mut last);
      std::mem::swap(&mut last, &mut row);
    }

    last[right.len()]
  }

  /// Formats `command`'s `help` line in the run `context` serves: name, usage, the development mark where the run does
  /// not hold it, and description.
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
