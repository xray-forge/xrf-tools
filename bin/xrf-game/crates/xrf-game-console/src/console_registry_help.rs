use xrf_game_command::{CommandArgumentError, CommandDeclaration, CommandSignature, CommandValues};
use xrf_text::EditDistance;

use crate::console_answer::ConsoleAnswer;
use crate::console_command::ConsoleCommand;
use crate::console_context::ConsoleContext;
use crate::console_family::ConsoleFamily;
use crate::console_help_arguments::ConsoleHelpArguments;
use crate::console_help_command::ConsoleHelpCommand;
use crate::console_registry::ConsoleRegistry;
use crate::console_variable::ConsoleVariable;

/// What `help` answers: every command, or the description of one name.
impl<F: ConsoleFamily> ConsoleRegistry<F> {
  /// Number of nearest names `help` offers for an unknown name.
  const NEAREST: usize = 3;

  /// Indent of a group's verb under its group in `help`.
  const VERB_INDENT: &'static str = "  ";

  /// Mark after a command's usage in `help` when the run does not hold the command.
  const DEVELOPMENT_MARK: &'static str = " (development)";

  /// Reads the words after `help` into its arguments.
  ///
  /// # Errors
  ///
  /// Refuses words past its bounds.
  pub(crate) fn read_help(words: &str) -> Result<ConsoleHelpArguments, CommandArgumentError> {
    ConsoleHelpCommand::read_arguments(&CommandValues::read_words(&ConsoleHelpCommand::signature(), words)?)
  }

  /// Answers `help`: every command, or the description of the given name.
  pub(crate) fn help(&self, context: &F::Context<'_>, arguments: ConsoleHelpArguments) -> ConsoleAnswer {
    match arguments.name {
      Some(asked) => self.describe_name(context, &asked),
      None => ConsoleAnswer::succeed(self.describe(context)),
    }
  }

  /// Formats `command`'s usage and help text, as `help` writes them after its name.
  pub(crate) fn describe_usage(command: &ConsoleCommand<F>) -> String {
    let signature: &CommandSignature = command.get_signature();
    let usage: String = signature.format_usage();

    if usage.is_empty() {
      String::from(signature.about)
    } else {
      format!("{usage} - {}", signature.about)
    }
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
  pub(crate) fn describe_group(&self, context: &F::Context<'_>, group: &str) -> Vec<String> {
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
  pub(crate) fn describe_group_alone(&self, group: &str) -> String {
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
      lines.push(ConsoleCommand::<F>::describe_development(command.get_name()));
    }

    lines
  }

  /// Formats the lines of `command`'s listed arguments, with supplied lists as `context` lists them now.
  fn describe_arguments<'a>(
    context: &'a F::Context<'_>,
    command: &'a ConsoleCommand<F>,
  ) -> impl Iterator<Item = String> + 'a {
    command
      .get_arguments()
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

    let signature: &CommandSignature = command.get_signature();
    let usage: String = signature.format_usage();
    let name: &str = command.get_name();

    if usage.is_empty() {
      format!("{name}{mark} - {}", signature.about)
    } else {
      format!("{name} {usage}{mark} - {}", signature.about)
    }
  }
}
