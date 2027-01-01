use std::fmt;

/// Reason a command's words or JSON are refused; its text is shown by the console and the bridge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandArgumentError {
  /// JSON that is not an object of arguments by name.
  NotObject { command: String },
  /// Unknown argument name, with every name the command takes.
  Unknown {
    command: String,
    name: String,
    names: Vec<&'static str>,
  },
  /// Missing required argument, with the command's whole usage.
  Missing {
    command: String,
    argument: &'static str,
    usage: String,
  },
  /// Argument given more than once.
  Twice { argument: &'static str },
  /// Word past the last one the command takes.
  Extra { command: String, word: String },
  /// Value of another kind than `expected`.
  Kind {
    argument: &'static str,
    expected: &'static str,
    given: String,
  },
  /// Switch word that is neither `on` nor `off`.
  Switch { given: String },
  /// Word that is none of a choice's values.
  Choice {
    argument: &'static str,
    given: String,
    values: &'static [&'static str],
  },
  /// Word that is none of the values the host lists now for a supplied argument.
  Supplied {
    argument: &'static str,
    given: String,
    values: Vec<String>,
  },
  /// Number past the argument's only declared bound (`above 0`, `at most 10`).
  Bound {
    argument: &'static str,
    given: String,
    bound: String,
  },
  /// Number outside the argument's bounds.
  Bounds {
    argument: &'static str,
    given: String,
    min: String,
    max: String,
  },
  /// Text longer than the argument takes, in characters.
  Length {
    argument: &'static str,
    length: usize,
    most: usize,
  },
  /// Checked values the arguments type did not read, because the type and the signature disagree.
  Read { command: String, error: String },
}

impl CommandArgumentError {
  /// Returns whether the value is of its argument's kind and only past its bounds.
  pub(crate) fn is_past_bounds(&self) -> bool {
    matches!(self, Self::Bound { .. } | Self::Bounds { .. })
  }
}

impl fmt::Display for CommandArgumentError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::NotObject { command } => write!(formatter, "{command}'s arguments must be an object"),
      Self::Unknown { command, name, names } if names.is_empty() => {
        write!(formatter, "{command} takes no argument {name}; it takes none")
      }
      Self::Unknown { command, name, names } => {
        write!(
          formatter,
          "{command} takes no argument {name}; it takes {}",
          names.join(", ")
        )
      }
      Self::Missing {
        command,
        argument,
        usage,
      } => write!(formatter, "{command} needs its {argument}: {command} {usage}"),
      Self::Twice { argument } => write!(formatter, "{argument} is given twice"),
      Self::Extra { command, word } => write!(formatter, "'{word}' is past what {command} takes"),
      Self::Kind {
        argument,
        expected,
        given,
      } => write!(formatter, "{argument} is {expected}, not '{given}'"),
      Self::Switch { given } => write!(formatter, "'{given}' is neither on nor off"),
      Self::Choice {
        argument,
        given,
        values,
      } => write!(formatter, "'{given}' is no {argument}: one of {}", values.join(", ")),
      Self::Supplied {
        argument,
        given,
        values,
      } if values.is_empty() => {
        write!(formatter, "'{given}' is no {argument}: none is listed now")
      }
      Self::Supplied {
        argument,
        given,
        values,
      } => {
        write!(formatter, "'{given}' is no {argument}: one of {}", values.join(", "))
      }
      Self::Bound { argument, given, bound } => write!(formatter, "{argument} is {given}, past its bound {bound}"),
      Self::Bounds {
        argument,
        given,
        min,
        max,
      } => write!(formatter, "{argument} is {given}, past its bounds {min} to {max}"),
      Self::Length { argument, length, most } => {
        write!(formatter, "{argument} is {length} characters, past the {most} it takes")
      }
      Self::Read { command, error } => write!(formatter, "{command}'s arguments do not read: {error}"),
    }
  }
}

impl std::error::Error for CommandArgumentError {}
