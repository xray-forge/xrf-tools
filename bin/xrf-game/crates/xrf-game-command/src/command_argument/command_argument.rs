use crate::command_kind::CommandKind;
use crate::command_presence::CommandPresence;

/// Argument of a command, as a field of the arguments type declares it.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandArgument {
  /// Name in JSON and `help`, as the field is written (`ticks`, `switch`).
  pub name: &'static str,
  /// Description for `help` and an agent's schema: the field's doc comment as one line.
  pub help: &'static str,
  pub kind: CommandKind,
  pub presence: CommandPresence,
  /// Declared usage (`<x> <y> <z>`) that replaces the derived one.
  pub usage: Option<&'static str>,
  /// Whether `help <command>` lists the values and completion offers them.
  ///
  /// True by default for a switch, a choice and a supplied list, whose values the host lists.
  pub is_listed: bool,
}

impl CommandArgument {
  /// Creates an argument, listed when its kind has values or its host supplies them.
  pub fn new(name: &'static str, help: &'static str, kind: CommandKind, presence: CommandPresence) -> Self {
    Self {
      name,
      help,
      is_listed: !kind.list_values().is_empty() || matches!(kind, CommandKind::Supplied { .. }),
      kind,
      presence,
      usage: None,
    }
  }

  /// Replaces the derived usage with `usage`.
  #[must_use]
  pub fn with_usage(self, usage: &'static str) -> Self {
    Self {
      usage: Some(usage),
      ..self
    }
  }

  /// Leaves the values out of `help <command>` and completion, for a choice whose usage already spells them.
  #[must_use]
  pub fn into_unlisted(self) -> Self {
    Self {
      is_listed: false,
      ..self
    }
  }

  /// Formats the usage for `help`: the declared one, else the name, or `on|off` for a switch.
  ///
  /// A required argument is written `<name>`, an optional one `[name]` and a repeated one `[name...]`.
  pub fn format_usage(&self) -> String {
    if let Some(usage) = self.usage {
      return String::from(usage);
    }

    let word: &str = match self.kind {
      CommandKind::Switch => "on|off",
      _ => self.name,
    };

    match self.presence {
      CommandPresence::Required => format!("<{word}>"),
      CommandPresence::Optional => format!("[{word}]"),
      CommandPresence::Repeated => format!("[{word}...]"),
    }
  }

  /// Returns the line in `help <command>` (`switch: on, off`), or `None` when no fixed values are listed.
  pub fn describe(&self) -> Option<String> {
    let values: &[&str] = self.kind.list_values();

    (self.is_listed && !values.is_empty()).then(|| format!("{}: {}", self.name, values.join(", ")))
  }
}
