use xrf_game_command::{CommandArgument, CommandKind};

use crate::console_context::ConsoleContext;
use crate::console_value::ConsoleValue;

/// Listed command argument at its position: its name, every accepted value, and the supplied list the context gives
/// the rest of. Declared from the list the command parses, so `help <command>` and completion offer exactly what it
/// accepts.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsoleArgument {
  /// Argument name as `help` shows it, such as `kind`, `view` or `switch`.
  pub name: String,
  /// Accepted values in list order.
  pub values: Vec<ConsoleValue>,
  /// The supplied list whose values the context lists at run time (`levels`); none for an argument of fixed values.
  pub supplied: Option<&'static str>,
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
    }
  }

  /// Lists the values it accepts, for completion: its own, then those `context` lists for its supplied list now.
  pub fn list_values<C: ConsoleContext + ?Sized>(&self, context: &C) -> Vec<ConsoleValue> {
    let mut values: Vec<ConsoleValue> = self.values.clone();

    if let Some(list) = self.supplied {
      values.extend(context.list_supplied(list).unwrap_or_default());
    }

    values
  }

  /// Describes it for `help <command>`, such as `kind: squads, smarts, switch`, a supplied list by the values `context`
  /// lists now or, listing none, by its name (`level: one of the levels, none listed now`); none where it lists no
  /// values.
  pub fn describe<C: ConsoleContext + ?Sized>(&self, context: &C) -> Option<String> {
    let values: Vec<ConsoleValue> = self.list_values(context);
    let names: Vec<&str> = values.iter().map(|value| value.name.as_str()).collect();

    match self.supplied {
      Some(list) if names.is_empty() => Some(format!("{}: one of the {list}, none listed now", self.name)),
      _ => (!names.is_empty()).then(|| format!("{}: {}", self.name, names.join(", "))),
    }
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
/// switch's and a choice's, a supplied list's as the context lists them; none for the rest and for one declared
/// unlisted, which still holds its place.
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
      ..Self::new(
        argument.name,
        values
          .iter()
          .map(|value| ConsoleValue::new(*value, Self::describe_value(&argument.kind, value))),
      )
    }
  }
}
