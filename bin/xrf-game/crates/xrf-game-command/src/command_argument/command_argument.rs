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
  /// Whether a line gives it only by its name (`actor=bandit`), never by its place.
  pub is_named: bool,
  /// Whether its words are pairs with names of their own (`subject=7`), so a name that is no argument's is one of them.
  pub takes_pairs: bool,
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
      is_named: false,
      takes_pairs: false,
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

  /// Lets a line give the argument only by its name.
  #[must_use]
  pub fn into_named(self) -> Self {
    Self { is_named: true, ..self }
  }

  /// Has the words of the argument, a repeated text, be pairs with names of their own.
  #[must_use]
  pub fn into_pairs(self) -> Self {
    Self {
      takes_pairs: true,
      ..self
    }
  }

  /// Returns whether a line may give the argument by its name: one of a single word, but for a keyword, which is its
  /// name.
  pub fn is_nameable(&self) -> bool {
    !matches!(
      self.kind,
      CommandKind::Flag | CommandKind::Point(_) | CommandKind::Rest { .. }
    )
  }

  /// Formats the usage for `help`: the declared one, else the name, or `on|off` for a switch.
  ///
  /// A required argument is written `<name>`, an optional one `[name]` and a repeated one `[name...]`. One given only
  /// by its name is written with it, `[actor=<actor>]`.
  pub fn format_usage(&self) -> String {
    if let Some(usage) = self.usage {
      return String::from(usage);
    }

    let word: &str = match self.kind {
      CommandKind::Switch => "on|off",
      _ => self.name,
    };

    if self.is_named {
      return match self.presence {
        CommandPresence::Required => format!("{0}=<{word}>", self.name),
        CommandPresence::Optional => format!("[{0}=<{word}>]", self.name),
        CommandPresence::Repeated => format!("[{0}=<{word}>...]", self.name),
      };
    }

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
