use xrf_game_command::CommandDeclaration;

use crate::console_argument::ConsoleArgument;
use crate::console_choice::ConsoleChoice;
use crate::console_completion::ConsoleCompletion;
use crate::console_context::ConsoleContext;
use crate::console_family::ConsoleFamily;
use crate::console_help_command::ConsoleHelpCommand;
use crate::console_registry::ConsoleRegistry;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// Completion of a typed line, as Tab does it.
impl<F: ConsoleFamily> ConsoleRegistry<F> {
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

        command.get_arguments().iter().find(|argument| argument.name == name)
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
        .get_arguments()
        .iter()
        .filter(|argument| !argument.is_named)
        .nth(place);

      if let Some(argument) = placed {
        offered.extend(argument.list_values(context));
      }

      offered.extend(
        command
          .get_arguments()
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

  /// Lists the verbs of `group` as completion values, each with its usage and help text.
  fn list_verb_values(&self, group: &str) -> Vec<ConsoleValue> {
    self
      .list_verbs(group)
      .map(|command| ConsoleValue::new(command.get_verb(), Self::describe_usage(command)))
      .collect()
  }
}
