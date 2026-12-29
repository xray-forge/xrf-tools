use xrf_game_command::{CommandArgument, CommandKind};

use crate::console_context::ConsoleContext;
use crate::console_value::ConsoleValue;

/// Listed argument of a command at its position, for `help <command>` and completion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleArgument {
  /// Argument name as `help` shows it, such as `kind`, `view` or `switch`.
  pub name: String,
  /// Accepted values in list order.
  pub values: Vec<ConsoleValue>,
  /// Name of the supplied list whose values the context lists at run time (`levels`); `None` for fixed values.
  pub supplied: Option<&'static str>,
  /// Whether a line gives it only by its name (`actor=bandit`).
  pub is_named: bool,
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
      supplied: None,
      is_named: false,
    }
  }

  /// Lists the values for completion: the fixed ones, then those `context` lists now for the supplied list.
  pub fn list_values<C: ConsoleContext + ?Sized>(&self, context: &C) -> Vec<ConsoleValue> {
    let mut values: Vec<ConsoleValue> = self.values.clone();

    if let Some(list) = self.supplied {
      values.extend(context.list_supplied(list).unwrap_or_default());
    }

    values
  }

  /// Formats the argument for `help <command>`, such as `kind: squads, smarts, switch`, or `None` when it lists no
  /// values.
  ///
  /// A supplied list that is empty now is named instead (`level: one of the levels, none listed now`).
  pub fn describe<C: ConsoleContext + ?Sized>(&self, context: &C) -> Option<String> {
    let values: Vec<ConsoleValue> = self.list_values(context);
    let names: Vec<&str> = values.iter().map(|value| value.name.as_str()).collect();

    match self.supplied {
      Some(list) if names.is_empty() => Some(format!("{}: one of the {list}, none listed now", self.name)),
      _ => (!names.is_empty()).then(|| format!("{}: {}", self.name, names.join(", "))),
    }
  }

  /// Returns the completion hint beside `value`: a switch's hint, empty for a choice.
  fn describe_value(kind: &CommandKind, value: &str) -> &'static str {
    match (kind, value) {
      (CommandKind::Switch, "on") => Self::SWITCH_ON_HINT,
      (CommandKind::Switch, "off") => Self::SWITCH_OFF_HINT,
      _ => "",
    }
  }
}

/// Converts a declared argument with its listed values; an unlisted one keeps its position without values.
impl From<&CommandArgument> for ConsoleArgument {
  fn from(argument: &CommandArgument) -> Self {
    let values: &[&str] = if argument.is_listed {
      argument.kind.list_values()
    } else {
      &[]
    };
    let supplied: Option<&'static str> = match argument.kind {
      CommandKind::Supplied { list, .. } if argument.is_listed => Some(list),
      _ => None,
    };

    Self {
      supplied,
      is_named: argument.is_named,
      ..Self::new(
        argument.name,
        values
          .iter()
          .map(|value| ConsoleValue::new(*value, Self::describe_value(&argument.kind, value))),
      )
    }
  }
}
