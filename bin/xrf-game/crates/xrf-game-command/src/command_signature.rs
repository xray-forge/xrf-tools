use serde_json::{Map, Value};

use crate::availability::command_availability::CommandAvailability;
use crate::command_argument::command_argument::CommandArgument;
use crate::command_exposure::CommandExposure;
use crate::command_presence::CommandPresence;

/// What a command is called and what it takes, which its console help, its line's words, its JSON and its agent's
/// schema are all read from: its name, its group, its about text, its arguments in order, the remote call agents reach
/// it by where it is exposed, and which runs hold it.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandSignature {
  /// The name a line names it by, within its group where it has one (`set` of `weather set`).
  pub name: &'static str,
  /// The noun it acts on, written before its name (`weather`); none for a lone command.
  pub group: Option<&'static str>,
  /// What it does, as `help` lists it.
  pub about: &'static str,
  pub arguments: Vec<CommandArgument>,
  /// The remote call agents reach it by rather than through a console line; none for a command not exposed.
  pub exposure: Option<CommandExposure>,
  /// Which runs hold it, its declaration's marker's value: every run, or development runs only.
  pub availability: CommandAvailability,
}

impl CommandSignature {
  /// Its whole name as a line starts with it: `weather set`, or `step` alone.
  pub fn format_name(&self) -> String {
    match self.group {
      Some(group) => format!("{group} {}", self.name),
      None => String::from(self.name),
    }
  }

  /// Its arguments' usages in order (`<x> <y> <z> [free]`); empty where it takes none.
  pub fn format_usage(&self) -> String {
    let usages: Vec<String> = self.arguments.iter().map(CommandArgument::format_usage).collect();

    usages.join(" ")
  }

  /// Its line in `help`: its name, its usage and what it does (`step [ticks] - runs ...`), as the console writes it.
  pub fn format_help(&self) -> String {
    let usage: String = self.format_usage();

    if usage.is_empty() {
      format!("{} - {}", self.format_name(), self.about)
    } else {
      format!("{} {usage} - {}", self.format_name(), self.about)
    }
  }

  /// `help <command>`'s lines: its help line, then each listed argument's values (`switch: on, off`).
  pub fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = vec![self.format_help()];

    lines.extend(self.arguments.iter().filter_map(CommandArgument::describe));

    lines
  }

  /// Its arguments as an agent's tool takes them, the bridge's style: an object of its arguments' properties by name,
  /// the required ones listed in order (none listed where none is), and no other names.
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
