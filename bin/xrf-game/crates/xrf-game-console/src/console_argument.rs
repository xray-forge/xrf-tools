use xrf_game_wire::{CommandArgument, CommandKind};

use crate::console_value::ConsoleValue;

/// Listed command argument at its position: its name and every accepted value. Declared from the list the command
/// parses, so `help <command>` and completion offer exactly what it accepts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleArgument {
  /// Argument name as `help` shows it, such as `kind`, `view` or `switch`.
  pub name: String,
  /// Accepted values in list order.
  pub values: Vec<ConsoleValue>,
}

impl ConsoleArgument {
  /// Completion hint beside a switch's `on`.
  pub const SWITCH_ON_HINT: &'static str = "switches it on";

  /// Completion hint beside a switch's `off`.
  pub const SWITCH_OFF_HINT: &'static str = "switches it off";

  /// Creates argument `name` accepting `values`.
  pub fn new(name: impl Into<String>, values: impl IntoIterator<Item = ConsoleValue>) -> Self {
    Self {
      name: name.into(),
      values: values.into_iter().collect(),
    }
  }

  /// Describes it for `help <command>`, such as `kind: squads, smarts, switch`; none where it lists no values.
  pub fn describe(&self) -> Option<String> {
    let names: Vec<&str> = self.values.iter().map(|value| value.name.as_str()).collect();

    (!names.is_empty()).then(|| format!("{}: {}", self.name, names.join(", ")))
  }

  /// The completion hint beside `value` of an argument of `kind`: a switch's; none for a choice's.
  fn describe_value(kind: &CommandKind, value: &str) -> &'static str {
    match (kind, value) {
      (CommandKind::Switch, "on") => Self::SWITCH_ON_HINT,
      (CommandKind::Switch, "off") => Self::SWITCH_OFF_HINT,
      _ => "",
    }
  }
}

/// A declared argument at its position, with its values as `help <command>` lists them and completion offers them: a
/// switch's and a choice's; none for the rest and for one declared unlisted, which still holds its place.
impl From<&CommandArgument> for ConsoleArgument {
  fn from(argument: &CommandArgument) -> Self {
    let values: &[&str] = if argument.is_listed {
      argument.kind.list_values()
    } else {
      &[]
    };

    Self::new(
      argument.name,
      values
        .iter()
        .map(|value| ConsoleValue::new(*value, Self::describe_value(&argument.kind, value))),
    )
  }
}
