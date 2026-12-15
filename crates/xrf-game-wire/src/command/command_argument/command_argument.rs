use crate::command::command_kind::CommandKind;
use crate::command::command_presence::CommandPresence;

/// One argument of a command, as its arguments' type declares it: its name, its help, the kind of value it takes and
/// how it is given. Its values are read and written as words and as JSON by its kind, and its usage and its list of
/// values written for `help`.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandArgument {
  /// The name its JSON is keyed by and `help` shows, as its field is written (`ticks`, `switch`).
  pub name: &'static str,
  /// What it is, for an agent's schema: its field's doc comment as one line.
  pub help: &'static str,
  pub kind: CommandKind,
  pub presence: CommandPresence,
  /// Its usage as its declaration writes it in place of the derived one (`<x> <y> <z>`); none for the derived one.
  pub usage: Option<&'static str>,
  /// Whether `help <command>` lists its values and completion offers them: a switch's, a choice's and a supplied
  /// list's, the last as its host lists them, unless declared unlisted.
  pub is_listed: bool,
}

impl CommandArgument {
  /// Argument `name` of `kind`, given as `presence`, its values listed where its kind has any or its host supplies
  /// them.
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

  /// This argument with `usage` written in place of the derived one.
  #[must_use]
  pub fn with_usage(self, usage: &'static str) -> Self {
    Self {
      usage: Some(usage),
      ..self
    }
  }

  /// This argument with its values left out of `help <command>`, as a choice its usage already spells.
  #[must_use]
  pub fn into_unlisted(self) -> Self {
    Self {
      is_listed: false,
      ..self
    }
  }

  /// Its usage as `help` writes it: as declared, else its name, a switch's `on|off`, in `<..>` where required, in
  /// `[..]` where it may be left out, `[name...]` where repeated.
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

  /// Its line in `help <command>`, its name and its values (`switch: on, off`); none where it is not listed.
  pub fn describe(&self) -> Option<String> {
    let values: &[&str] = self.kind.list_values();

    (self.is_listed && !values.is_empty()).then(|| format!("{}: {}", self.name, values.join(", ")))
  }
}
