use serde_json::{Map, Value};

use crate::availability::command_availability::CommandAvailability;
use crate::command_argument::command_argument::CommandArgument;
use crate::command_exposure::CommandExposure;
use crate::command_presence::CommandPresence;

/// Name, arguments and availability of a command, from which its help, words, JSON and schema are read.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandSignature {
  /// Name in a line, after the group if any (`set` of `weather set`).
  pub name: &'static str,
  /// Group written before the name (`weather`); `None` for a lone command.
  pub group: Option<&'static str>,
  /// Help text in `help`.
  pub about: &'static str,
  pub arguments: Vec<CommandArgument>,
  /// Remote call for agents; `None` for a command reached only by console lines.
  pub exposure: Option<CommandExposure>,
  /// Runs that hold the command.
  pub availability: CommandAvailability,
}

impl CommandSignature {
  /// Formats the whole name that starts a line: `weather set`, or `step` alone.
  pub fn format_name(&self) -> String {
    match self.group {
      Some(group) => format!("{group} {}", self.name),
      None => String::from(self.name),
    }
  }

  /// Formats the arguments' usages in order (`<x> <y> <z> [free]`), empty for no arguments.
  pub fn format_usage(&self) -> String {
    let usages: Vec<String> = self.arguments.iter().map(CommandArgument::format_usage).collect();

    usages.join(" ")
  }

  /// Formats the line in `help`: name, usage and help text (`step [ticks] - runs ...`).
  pub fn format_help(&self) -> String {
    let usage: String = self.format_usage();

    if usage.is_empty() {
      format!("{} - {}", self.format_name(), self.about)
    } else {
      format!("{} {usage} - {}", self.format_name(), self.about)
    }
  }

  /// Lists the lines of `help <command>`: the help line, then the values of each listed argument (`switch: on, off`).
  pub fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.format_help()];

    lines.extend(self.arguments.iter().filter_map(CommandArgument::describe));

    lines
  }

  /// Creates the JSON schema of the arguments: an object of their properties by name, with no other names allowed.
  ///
  /// Required arguments are listed in order; the `required` key is absent when there are none.
  pub fn create_schema(&self) -> Value {
    let properties: Map<String, Value> = self
      .arguments
      .iter()
      .map(|argument| (String::from(argument.name), argument.create_schema()))
      .collect();
    let required: Vec<Value> = self
      .arguments
      .iter()
      .filter(|argument| argument.presence == CommandPresence::Required)
      .map(|argument| Value::from(argument.name))
      .collect();
    let mut schema: Map<String, Value> = Map::from_iter([
      (String::from("type"), Value::from("object")),
      (String::from("properties"), Value::Object(properties)),
    ]);

    if !required.is_empty() {
      schema.insert(String::from("required"), Value::Array(required));
    }

    schema.insert(String::from("additionalProperties"), Value::Bool(false));

    Value::Object(schema)
  }
}
