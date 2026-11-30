use std::collections::BTreeMap;
use std::str::SplitWhitespace;

use crate::console_answer::ConsoleAnswer;
use crate::console_argument::ConsoleArgument;
use crate::console_choice::ConsoleChoice;
use crate::console_command::ConsoleCommand;
use crate::console_completion::ConsoleCompletion;
use crate::console_context::ConsoleContext;
use crate::console_family::ConsoleFamily;
use crate::console_line::ConsoleLine;
use crate::console_reply::ConsoleReply;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// The console's commands over the contexts of a family `F`, run by the line typed, as X-Ray's console runs them: a
/// command's name and what follows it, a variable's name alone to show it, or with a value to set it. `help` and `list`
/// are its own. It keeps no context: each line is run against one borrowed for that line, which owns the variables.
///
/// `register` is its hook point: any system, and later a script, adds a command there, and one registered under a name
/// already taken, `help` and `list` included, overrides it.
pub struct ConsoleRegistry<F: ConsoleFamily> {
  /// The commands registered, by name.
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
  /// Lists the commands and how variables are used; with a name, says what that command or variable takes.
  pub const HELP: &'static str = "help";

  /// Lists the variables, those whose name holds what follows it where something does.
  pub const LIST: &'static str = "list";

  /// How `help` is written, as `help` lists it.
  const HELP_USAGE: &'static str = "[name]";

  /// What `help` does, as `help` lists it and the suggestions hint it.
  const HELP_TEXT: &'static str = "the commands; with a command's or a variable's name, what it takes";

  /// How `list` is written and what it does, as `help` lists it and the suggestions hint it.
  const LIST_TEXT: &'static str = "[part] - the variables, those whose name holds part";

  /// How many variables an unknown name suggests.
  const SUGGESTED: usize = 5;

  /// How many of the nearest names `help` offers for a name that is none.
  const NEAREST: usize = 3;

  /// Adds `command`, overriding one registered under its name before, answering it. An override, of a command or of
  /// `help` or `list`, is logged once, so a mod's command taking the place of another is seen.
  pub fn register(&mut self, command: ConsoleCommand<F>) -> Option<ConsoleCommand<F>> {
    let name: String = command.name.clone();
    let replaced: Option<ConsoleCommand<F>> = self.commands.insert(name.clone(), command);

    if replaced.is_some() {
      log::info!("Console command '{name}' replaces the one registered under its name before");
    } else if name == Self::HELP || name == Self::LIST {
      log::info!("Console command '{name}' takes the place of the console's own");
    }

    replaced
  }

  /// The registry with `command` added, as [`Self::register`] adds it.
  #[must_use]
  pub fn with(mut self, command: ConsoleCommand<F>) -> Self {
    self.register(command);

    self
  }

  /// Runs the line `text` against `context`: a registered command first, then `help` and `list`, then a variable. A
  /// blank line answers nothing; a name that is none of them fails, suggesting variables whose name holds it. Only a
  /// command may answer later; the rest answer at once.
  pub fn execute(&self, context: &mut F::Context<'_>, text: &str) -> ConsoleReply {
    match ConsoleLine::parse(text) {
      Some(line) => match self.commands.get(line.name) {
        Some(command) => (command.run)(context, line.argument),
        None => ConsoleReply::Now(self.execute_builtin(context, line)),
      },
      None => ConsoleReply::Now(ConsoleAnswer::default()),
    }
  }

  /// Runs `line`, which names no registered command: `help`, `list`, or a variable.
  fn execute_builtin(&self, context: &mut F::Context<'_>, line: ConsoleLine<'_>) -> ConsoleAnswer {
    if line.name == Self::HELP {
      return match line.argument {
        Some(asked) => self.describe_name(context, asked),
        None => ConsoleAnswer::succeed(self.describe()),
      };
    }

    if line.name == Self::LIST {
      return Self::list(context, line.argument.unwrap_or_default());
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

  /// Completes the line being typed, as Tab does. Its first word completes from every command and variable name: to
  /// the longest start every name it may still be shares, then a space once one is left, every choice left taken to
  /// its next dot. A later word completes by the same rule from the values the command's argument in that place takes,
  /// in their own order, or for `help` from the names again; a word where the command takes no listed one, or that no
  /// value starts, leaves the line as it is with no choice.
  pub fn complete(&self, context: &F::Context<'_>, line: &str) -> ConsoleCompletion {
    let start: usize = line.len() - line.trim_start().len();

    match line[start..].find(char::is_whitespace) {
      None => self.complete_name(context, line, start),
      Some(end) => self.complete_argument(context, line, &line[start..start + end]),
    }
  }

  /// Completes the name `line` holds from `start` to its end, from every command and variable, what comes before it
  /// kept.
  fn complete_name(&self, context: &F::Context<'_>, line: &str, start: usize) -> ConsoleCompletion {
    let (before, typed): (&str, &str) = line.split_at(start);

    if typed.is_empty() {
      return Self::leave(line);
    }

    let variables: Vec<ConsoleVariable> = context.list_variables();
    let mut names: Vec<&str> = self
      .list_builtins()
      .chain(self.commands.keys().map(String::as_str))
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

  /// Completes the word `line` ends with, past the command `name` it starts with: a value of the command's argument in
  /// that place, or a name for `help`.
  fn complete_argument(&self, context: &F::Context<'_>, line: &str, name: &str) -> ConsoleCompletion {
    let typed: usize = line
      .chars()
      .rev()
      .take_while(|character| !character.is_whitespace())
      .map(char::len_utf8)
      .sum();
    let start: usize = line.len() - typed;
    let (before, word): (&str, &str) = line.split_at(start);
    let place: usize = before.split_whitespace().count() - 1;

    if name == Self::HELP && !self.commands.contains_key(Self::HELP) {
      return if place == 0 {
        self.complete_name(context, line, start)
      } else {
        Self::leave(line)
      };
    }

    let Some(argument) = self.commands.get(name).and_then(|command| command.arguments.get(place)) else {
      return Self::leave(line);
    };
    let lowered: String = word.to_ascii_lowercase();
    let values: Vec<&ConsoleValue> = argument
      .values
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

  /// `line` left as it is, with no choice.
  fn leave(line: &str) -> ConsoleCompletion {
    ConsoleCompletion {
      line: line.to_owned(),
      choices: Vec::new(),
    }
  }

  /// How many bytes every one of `names` starts with alike, cut on a whole character; none for no names.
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

  /// The hint beside the choice `name`: how many of `names` a group holds, a variable's value, or a command's use.
  fn describe_choice(&self, name: &str, names: &[&str], variables: &[ConsoleVariable]) -> String {
    if name.ends_with('.') {
      let count: usize = names.iter().filter(|other| other.starts_with(name)).count();

      return format!("{count} {}", if count == 1 { "variable" } else { "variables" });
    }

    if let Some(variable) = variables.iter().find(|variable| variable.name == name) {
      return format!("= {}", variable.value);
    }

    match self.commands.get(name) {
      Some(command) if command.usage.is_empty() => command.help.clone(),
      Some(command) => format!("{} - {}", command.usage, command.help),
      None if name == Self::HELP => format!("{} - {}", Self::HELP_USAGE, Self::HELP_TEXT),
      None => String::from(Self::LIST_TEXT),
    }
  }

  /// `help` and `list`, those no registered command overrides.
  fn list_builtins(&self) -> impl Iterator<Item = &str> {
    [Self::HELP, Self::LIST]
      .into_iter()
      .filter(|name| !self.commands.contains_key(*name))
  }

  /// The line `help` lists for the built-in `name`, as it is written and what it does.
  fn describe_builtin(name: &str) -> String {
    if name == Self::HELP {
      format!("{} {} - {}", Self::HELP, Self::HELP_USAGE, Self::HELP_TEXT)
    } else {
      format!("{} {}", Self::LIST, Self::LIST_TEXT)
    }
  }

  /// `help`'s lines: every command with how it is written and what it does, then how variables are used.
  fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.list_builtins().map(Self::describe_builtin).collect();

    lines.extend(self.commands.values().map(Self::format_command));
    lines.push(String::from("<variable> shows it, <variable> <value> sets it"));

    lines
  }

  /// `help <asked>`'s lines: a command's use and the lists its words come from, a variable's value and what the
  /// context knows of it, or a group's count of variables; refused for a second word, and for a name that is none of
  /// them, offering the nearest names.
  fn describe_name(&self, context: &F::Context<'_>, asked: &str) -> ConsoleAnswer {
    let mut words: SplitWhitespace<'_> = asked.split_whitespace();
    let name: &str = words.next().unwrap_or_default();

    if let Some(extra) = words.next() {
      return ConsoleAnswer::fail(format!("'{extra}' is past what help takes: one command or variable"));
    }

    if let Some(command) = self.commands.get(name) {
      let mut lines: Vec<String> = vec![Self::format_command(command)];

      lines.extend(command.arguments.iter().map(ConsoleArgument::describe));

      return ConsoleAnswer::succeed(lines);
    }

    if self.list_builtins().any(|builtin| builtin == name) {
      return ConsoleAnswer::succeed(vec![Self::describe_builtin(name)]);
    }

    let variables: Vec<ConsoleVariable> = context.list_variables();

    if let Some(variable) = variables.iter().find(|variable| variable.name == name) {
      let mut lines: Vec<String> = vec![Self::format_variable(variable)];

      lines.extend(context.describe_variable(name).unwrap_or_default());

      return ConsoleAnswer::succeed(lines);
    }

    let group: String = format!("{}.", name.trim_end_matches('.'));
    let grouped: usize = variables
      .iter()
      .filter(|variable| variable.name.starts_with(&group))
      .count();

    if grouped > 0 {
      return ConsoleAnswer::succeed(vec![format!(
        "{group} is a group of {grouped} variables; `list {group}` lists them"
      )]);
    }

    ConsoleAnswer::fail(format!(
      "No command or variable is named '{name}'; the nearest are {}",
      self.find_nearest(name, &variables).join(", ")
    ))
  }

  /// The names nearest `name` by how many characters it takes to change one into the other, the nearest first and
  /// ties in name order, every command and variable among them.
  fn find_nearest<'a>(&'a self, name: &str, variables: &'a [ConsoleVariable]) -> Vec<&'a str> {
    let mut names: Vec<&str> = self
      .list_builtins()
      .chain(self.commands.keys().map(String::as_str))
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

  /// How many characters one of `left` and `right` takes to change into the other, each put in, taken out or replaced
  /// (Levenshtein's distance).
  fn measure_distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut row: Vec<usize> = (0..=right.len()).collect();

    for (index, left_character) in left.chars().enumerate() {
      let mut diagonal: usize = row[0];

      row[0] = index + 1;

      for (column, right_character) in right.iter().enumerate() {
        let above: usize = row[column + 1];
        let replaced: usize = diagonal + usize::from(left_character != *right_character);

        row[column + 1] = replaced.min(above + 1).min(row[column] + 1);
        diagonal = above;
      }
    }

    row[right.len()]
  }

  /// `command` as `help` lists it: its name, how it is written, and what it does.
  fn format_command(command: &ConsoleCommand<F>) -> String {
    if command.usage.is_empty() {
      format!("{} - {}", command.name, command.help)
    } else {
      format!("{} {} - {}", command.name, command.usage, command.help)
    }
  }

  /// `list`'s lines: the variables whose name holds `part`, every one for none.
  fn list(context: &F::Context<'_>, part: &str) -> ConsoleAnswer {
    let lines: Vec<String> = context
      .list_variables()
      .iter()
      .filter(|variable| variable.name.contains(part))
      .map(Self::format_variable)
      .collect();

    if lines.is_empty() {
      return ConsoleAnswer::fail(format!("No variable's name holds '{part}'"));
    }

    ConsoleAnswer::succeed(lines)
  }

  /// `variable` as the console shows it: `name = value`.
  fn format_variable(variable: &ConsoleVariable) -> String {
    format!("{} = {}", variable.name, variable.value)
  }
}
